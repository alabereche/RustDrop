use crate::error::RustDropError;
use mp3lame_encoder::{Bitrate, Builder, DualPcm, FlushNoGap, Quality};
use std::fs::File;
use std::io::Write;
use std::mem::MaybeUninit;
use symphonia::core::audio::SampleBuffer;
use symphonia::core::codecs::{DecoderOptions, CODEC_TYPE_NULL};
use symphonia::core::formats::FormatOptions;
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;
use symphonia::core::probe::Hint;

/// Decode input media (M4A/AAC/MP3/WAV) using pure-Rust `symphonia` and encode real MP3 via LAME,
/// prepending ID3v2.3 metadata (UTF-16 Arabic Title/Artist/Album + embedded JPEG cover art!).
pub fn convert_to_mp3(
    input_path: &str,
    output_path: &str,
    bitrate_kbps: u32,
    title: &str,
    artist: &str,
    cover_jpeg: Option<&[u8]>,
) -> Result<String, RustDropError> {
    let (sample_rate, channels, pcm_i16) = decode_to_interleaved_i16(input_path)?;
    if pcm_i16.is_empty() {
        return Err(RustDropError::Internal("لم يتم العثور على عينات صوتية".into()));
    }

    let mut builder = Builder::new()
        .ok_or_else(|| RustDropError::Internal("فشل تهيئة مشفّر MP3".into()))?;
    builder
        .set_num_channels(if channels >= 2 { 2 } else { 1 })
        .map_err(|e| RustDropError::Internal(format!("channels: {e:?}")))?;
    builder
        .set_sample_rate(sample_rate)
        .map_err(|e| RustDropError::Internal(format!("sample_rate: {e:?}")))?;

    let br = match bitrate_kbps {
        256.. => Bitrate::Kbps320,
        160..=255 => Bitrate::Kbps192,
        _ => Bitrate::Kbps128,
    };
    builder
        .set_brate(br)
        .map_err(|e| RustDropError::Internal(format!("bitrate: {e:?}")))?;
    builder
        .set_quality(Quality::Good)
        .map_err(|e| RustDropError::Internal(format!("quality: {e:?}")))?;

    let mut encoder = builder
        .build()
        .map_err(|e| RustDropError::Internal(format!("lame build: {e:?}")))?;

    let mut left = Vec::with_capacity(pcm_i16.len() / channels.max(1));
    let mut right = Vec::with_capacity(pcm_i16.len() / channels.max(1));

    if channels >= 2 {
        let ch = channels;
        for frame in pcm_i16.chunks_exact(ch) {
            left.push(frame[0]);
            right.push(frame[1]);
        }
    } else {
        left.extend_from_slice(&pcm_i16);
        right.extend_from_slice(&pcm_i16);
    }

    let mut mp3_bytes = Vec::with_capacity((left.len() / 8).max(4096));

    // Encode in 4096-sample chunks to keep mobile RAM usage tiny
    let mut scratch: Vec<MaybeUninit<u8>> = vec![MaybeUninit::uninit(); 16384];
    for (l_chunk, r_chunk) in left.chunks(4096).zip(right.chunks(4096)) {
        let needed = mp3lame_encoder::max_required_buffer_size(l_chunk.len());
        if scratch.len() < needed {
            scratch.resize(needed, MaybeUninit::uninit());
        }
        let encoded_len = encoder
            .encode(
                DualPcm {
                    left: l_chunk,
                    right: r_chunk,
                },
                &mut scratch,
            )
            .map_err(|e| RustDropError::Internal(format!("mp3 encode: {e:?}")))?;
        for b in &scratch[..encoded_len] {
            // SAFETY: LAME guarantees `encoded_len` bytes were initialized
            mp3_bytes.push(unsafe { b.assume_init() });
        }
    }

    let flushed_len = encoder
        .flush::<FlushNoGap>(&mut scratch)
        .map_err(|e| RustDropError::Internal(format!("mp3 flush: {e:?}")))?;
    for b in &scratch[..flushed_len] {
        mp3_bytes.push(unsafe { b.assume_init() });
    }

    let mut out = File::create(output_path)?;
    // Write ID3v2.3 tag with Arabic UTF-16 Title/Artist/Album + JPEG Cover Art
    let id3 = build_id3v23_tag(title, artist, "RustDrop", cover_jpeg);
    out.write_all(&id3)?;
    out.write_all(&mp3_bytes)?;
    out.flush()?;
    Ok(output_path.to_string())
}

/// Decode input media to standard 16-bit PCM RIFF `.wav` using pure-Rust `symphonia`.
pub fn convert_to_wav(input_path: &str, output_path: &str) -> Result<String, RustDropError> {
    let (sample_rate, channels, pcm_i16) = decode_to_interleaved_i16(input_path)?;
    let ch = channels.min(2) as u16;
    let byte_rate = sample_rate * ch as u32 * 2;
    let block_align = ch * 2;
    let data_len = (pcm_i16.len() * 2) as u32;

    let mut out = File::create(output_path)?;
    out.write_all(b"RIFF")?;
    out.write_all(&(36 + data_len).to_le_bytes())?;
    out.write_all(b"WAVE")?;
    out.write_all(b"fmt ")?;
    out.write_all(&16u32.to_le_bytes())?;
    out.write_all(&1u16.to_le_bytes())?; // PCM
    out.write_all(&ch.to_le_bytes())?;
    out.write_all(&sample_rate.to_le_bytes())?;
    out.write_all(&byte_rate.to_le_bytes())?;
    out.write_all(&block_align.to_le_bytes())?;
    out.write_all(&16u16.to_le_bytes())?;
    out.write_all(b"data")?;
    out.write_all(&data_len.to_le_bytes())?;
    for sample in pcm_i16 {
        out.write_all(&sample.to_le_bytes())?;
    }
    out.flush()?;
    Ok(output_path.to_string())
}

/// Decode any supported container (M4A/AAC/MP3/WAV) into interleaved i16 PCM.
fn decode_to_interleaved_i16(path: &str) -> Result<(u32, usize, Vec<i16>), RustDropError> {
    let src = File::open(path)?;
    let mss = MediaSourceStream::new(Box::new(src), Default::default());

    let mut hint = Hint::new();
    if let Some(ext) = std::path::Path::new(path).extension().and_then(|s| s.to_str()) {
        hint.with_extension(ext);
    }

    let probed = symphonia::default::get_probe()
        .format(
            &hint,
            mss,
            &FormatOptions::default(),
            &MetadataOptions::default(),
        )
        .map_err(|e| RustDropError::Internal(format!("probe audio: {e}")))?;

    let mut format = probed.format;
    let track = format
        .tracks()
        .iter()
        .find(|t| t.codec_params.codec != CODEC_TYPE_NULL)
        .ok_or_else(|| RustDropError::Internal("لا يوجد مسار صوتي".into()))?;
    let track_id = track.id;
    let sample_rate = track.codec_params.sample_rate.unwrap_or(44100);
    let channels = track
        .codec_params
        .channels
        .map(|c| c.count())
        .unwrap_or(2)
        .max(1);

    let mut decoder = symphonia::default::get_codecs()
        .make(&track.codec_params, &DecoderOptions::default())
        .map_err(|e| RustDropError::Internal(format!("decoder init: {e}")))?;

    let mut samples: Vec<i16> = Vec::new();
    let mut sample_buf: Option<SampleBuffer<i16>> = None;

    while let Ok(packet) = format.next_packet() {
        if packet.track_id() != track_id {
            continue;
        }
        match decoder.decode(&packet) {
            Ok(audio_buf) => {
                if sample_buf.is_none() {
                    let spec = *audio_buf.spec();
                    let duration = audio_buf.capacity() as u64;
                    sample_buf = Some(SampleBuffer::<i16>::new(duration, spec));
                }
                if let Some(buf) = sample_buf.as_mut() {
                    buf.copy_interleaved_ref(audio_buf);
                    samples.extend_from_slice(buf.samples());
                }
            }
            Err(symphonia::core::errors::Error::DecodeError(_)) => continue,
            Err(_) => break,
        }
    }

    Ok((sample_rate, channels, samples))
}

/// Losslessly remux YouTube WebM/Opus (`itag 249/250/251`) into a standard RFC 7845 `.ogg` file!
/// Pure Rust, zero re-encoding, instant, preserves original Opus audio & embeds Title/Artist comments.
pub fn remux_webm_opus_to_ogg(
    input_path: &str,
    output_path: &str,
    title: &str,
    artist: &str,
) -> Result<String, RustDropError> {
    let data = std::fs::read(input_path)?;
    let packets = extract_webm_opus_packets(&data)?;
    if packets.is_empty() {
        return Err(RustDropError::Internal("لم يتم العثور على حزم Opus".into()));
    }

    let mut out = File::create(output_path)?;
    let serial: u32 = 0x5253_5444; // "RSTD"
    let mut page_seq: u32 = 0;

    // 1) OpusHead (BOS page, granule 0)
    let mut opus_head = Vec::with_capacity(19);
    opus_head.extend_from_slice(b"OpusHead");
    opus_head.push(1); // version
    opus_head.push(2); // stereo channels
    opus_head.extend_from_slice(&312u16.to_le_bytes()); // pre-skip (typical Opus)
    opus_head.extend_from_slice(&48000u32.to_le_bytes()); // input sample rate
    opus_head.extend_from_slice(&0i16.to_le_bytes()); // output gain
    opus_head.push(0); // mapping family 0
    write_ogg_page(&mut out, serial, page_seq, 0x02, 0, &[&opus_head])?;
    page_seq += 1;

    // 2) OpusTags (Vorbis comments with Arabic UTF-8 title & artist)
    let mut opus_tags = Vec::new();
    opus_tags.extend_from_slice(b"OpusTags");
    let vendor = b"RustDrop";
    opus_tags.extend_from_slice(&(vendor.len() as u32).to_le_bytes());
    opus_tags.extend_from_slice(vendor);
    let mut comments = Vec::new();
    if !title.is_empty() {
        comments.push(format!("TITLE={title}"));
    }
    if !artist.is_empty() {
        comments.push(format!("ARTIST={artist}"));
    }
    opus_tags.extend_from_slice(&(comments.len() as u32).to_le_bytes());
    for c in comments {
        let cb = c.as_bytes();
        opus_tags.extend_from_slice(&(cb.len() as u32).to_le_bytes());
        opus_tags.extend_from_slice(cb);
    }
    write_ogg_page(&mut out, serial, page_seq, 0x00, 0, &[&opus_tags])?;
    page_seq += 1;

    // 3) Audio packets grouped cleanly into Ogg pages (~50 packets/page = 1 sec)
    let mut granule: u64 = 0;
    let total = packets.len();
    let mut pos = 0;
    while pos < total {
        let end = (pos + 25).min(total);
        let batch: Vec<&[u8]> = packets[pos..end].iter().map(|v| v.as_slice()).collect();
        for pkt in &batch {
            granule += opus_packet_samples(pkt) as u64;
        }
        let header_type = if end == total { 0x04 } else { 0x00 }; // EOS on last page
        write_ogg_page(&mut out, serial, page_seq, header_type, granule, &batch)?;
        page_seq += 1;
        pos = end;
    }

    out.flush()?;
    Ok(output_path.to_string())
}

/// Extract Opus packet payloads from WebM SimpleBlock (0xA3) elements.
fn extract_webm_opus_packets(data: &[u8]) -> Result<Vec<Vec<u8>>, RustDropError> {
    let mut packets = Vec::new();
    let mut i = 0;
    // Scan cleanly for Cluster (0x1F 0x43 0xB6 0x75) first to avoid false 0xA3 in headers
    let cluster_magic = [0x1Fu8, 0x43, 0xB6, 0x75];
    while i + 4 < data.len() {
        if data[i..i + 4] == cluster_magic {
            break;
        }
        i += 1;
    }
    if i + 4 >= data.len() {
        i = 0;
    }

    // Walk EBML clusters & SimpleBlocks (0xA3) / Block (0xA1)
    while i < data.len() {
        let b = data[i];
        if i + 4 <= data.len() && data[i..i + 4] == cluster_magic {
            i += 4;
            let (_, vlen) = match read_vint(&data[i..]) {
                Some(v) => v,
                None => break,
            };
            i += vlen;
            continue;
        }
        if b == 0xA3 || b == 0xA1 {
            i += 1;
            let (block_size, vlen) = match read_vint(&data[i..]) {
                Some(v) => v,
                None => break,
            };
            i += vlen;
            let size = block_size as usize;
            if size >= 4 && i + size <= data.len() {
                let block = &data[i..i + size];
                // Skip track number vint + 2-byte timecode + 1-byte flags
                if let Some((track_num, tlen)) = read_vint(block) {
                    if track_num == 1 && block.len() > tlen + 3 {
                        let flags = block[tlen + 2];
                        let lacing = (flags >> 1) & 0x03;
                        if lacing == 0 {
                            packets.push(block[tlen + 3..].to_vec());
                        }
                    }
                }
                i += size;
                continue;
            }
        }
        // Skip known tiny elements cleanly when not matched
        if b == 0xE7 || b == 0x9B || b == 0xBF {
            i += 1;
            if let Some((sz, vlen)) = read_vint(&data[i..]) {
                i += vlen + sz as usize;
                continue;
            }
        }
        i += 1;
    }

    Ok(packets)
}

fn read_vint(slice: &[u8]) -> Option<(u64, usize)> {
    let first = *slice.first()?;
    if first == 0 {
        return None;
    }
    let len = first.leading_zeros() as usize + 1;
    if len > slice.len() || len > 8 {
        return None;
    }
    let mask = if len == 8 { 0 } else { 0xFFu8 >> len };
    let mut val = (first & mask) as u64;
    for &b in &slice[1..len] {
        val = (val << 8) | b as u64;
    }
    Some((val, len))
}

fn opus_packet_samples(pkt: &[u8]) -> u32 {
    if pkt.is_empty() {
        return 960;
    }
    let toc = pkt[0];
    let config = toc >> 3;
    let frame_samples = match config {
        0..=11 => match config % 4 {
            0 => 480,
            1 => 960,
            2 => 1920,
            _ => 2880,
        },
        12..=15 => if config % 2 == 0 { 480 } else { 960 },
        _ => match config % 4 {
            0 => 120,
            1 => 240,
            2 => 480,
            _ => 960,
        },
    };
    let count = match toc & 0x03 {
        0 => 1,
        1 | 2 => 2,
        _ => pkt.get(1).map(|&b| (b & 0x3F).max(1) as u32).unwrap_or(1),
    };
    frame_samples * count
}

fn write_ogg_page(
    out: &mut File,
    serial: u32,
    seq: u32,
    header_type: u8,
    granule: u64,
    packets: &[&[u8]],
) -> Result<(), RustDropError> {
    let mut lacing = Vec::new();
    let mut body = Vec::new();
    for pkt in packets {
        let mut remaining = pkt.len();
        while remaining >= 255 {
            lacing.push(255u8);
            remaining -= 255;
        }
        lacing.push(remaining as u8);
        body.extend_from_slice(pkt);
    }

    let mut page = Vec::with_capacity(27 + lacing.len() + body.len());
    page.extend_from_slice(b"OggS");
    page.push(0); // version
    page.push(header_type);
    page.extend_from_slice(&granule.to_le_bytes());
    page.extend_from_slice(&serial.to_le_bytes());
    page.extend_from_slice(&seq.to_le_bytes());
    page.extend_from_slice(&0u32.to_le_bytes()); // CRC placeholder
    page.push(lacing.len() as u8);
    page.extend_from_slice(&lacing);
    page.extend_from_slice(&body);

    let crc = ogg_crc32(&page);
    page[22..26].copy_from_slice(&crc.to_le_bytes());
    out.write_all(&page)?;
    Ok(())
}

fn ogg_crc32(data: &[u8]) -> u32 {
    let mut crc = 0u32;
    for &b in data {
        crc ^= (b as u32) << 24;
        for _ in 0..8 {
            if (crc & 0x8000_0000) != 0 {
                crc = (crc << 1) ^ 0x04C1_1DB7;
            } else {
                crc <<= 1;
            }
        }
    }
    crc
}

/// Pure-Rust ID3v2.3 tag builder supporting Arabic UTF-16LE strings + embedded JPEG cover art (`APIC`).
pub fn build_id3v23_tag(
    title: &str,
    artist: &str,
    album: &str,
    cover_jpeg: Option<&[u8]>,
) -> Vec<u8> {
    let mut frames = Vec::new();
    if !title.is_empty() {
        frames.extend_from_slice(&id3_text_frame(b"TIT2", title));
    }
    if !artist.is_empty() {
        frames.extend_from_slice(&id3_text_frame(b"TPE1", artist));
    }
    if !album.is_empty() {
        frames.extend_from_slice(&id3_text_frame(b"TALB", album));
    }
    if let Some(jpeg) = cover_jpeg {
        if jpeg.len() > 100 && jpeg.len() < 4 * 1024 * 1024 {
            let mut payload = Vec::with_capacity(jpeg.len() + 16);
            payload.push(0x00); // ISO-8859-1 description encoding
            payload.extend_from_slice(b"image/jpeg\0");
            payload.push(0x03); // front cover
            payload.push(0x00); // empty description
            payload.extend_from_slice(jpeg);

            frames.extend_from_slice(b"APIC");
            frames.extend_from_slice(&(payload.len() as u32).to_be_bytes());
            frames.extend_from_slice(&[0x00, 0x00]); // flags
            frames.extend_from_slice(&payload);
        }
    }

    let size = frames.len() as u32;
    let synchsafe = [
        ((size >> 21) & 0x7F) as u8,
        ((size >> 14) & 0x7F) as u8,
        ((size >> 7) & 0x7F) as u8,
        (size & 0x7F) as u8,
    ];

    let mut tag = Vec::with_capacity(10 + frames.len());
    tag.extend_from_slice(b"ID3");
    tag.extend_from_slice(&[3, 0, 0]); // ID3v2.3, no flags
    tag.extend_from_slice(&synchsafe);
    tag.extend_from_slice(&frames);
    tag
}

fn id3_text_frame(id: &[u8; 4], text: &str) -> Vec<u8> {
    let mut payload = Vec::new();
    payload.push(0x01); // UTF-16 with BOM
    payload.extend_from_slice(&[0xFF, 0xFE]); // LE BOM
    for code_unit in text.encode_utf16() {
        payload.extend_from_slice(&code_unit.to_le_bytes());
    }

    let mut frame = Vec::with_capacity(10 + payload.len());
    frame.extend_from_slice(id);
    frame.extend_from_slice(&(payload.len() as u32).to_be_bytes());
    frame.extend_from_slice(&[0x00, 0x00]);
    frame.extend_from_slice(&payload);
    frame
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_valid_id3v23_arabic_tag() {
        let fake_jpg = vec![0xFFu8; 150];
        let tag = build_id3v23_tag("أغنية تجريبية", "قناة تقنية", "RustDrop", Some(&fake_jpg));
        assert_eq!(&tag[..3], b"ID3");
        assert_eq!(tag[3], 3);
        assert!(tag.windows(4).any(|w| w == b"TIT2"));
        assert!(tag.windows(4).any(|w| w == b"TPE1"));
        assert!(tag.windows(4).any(|w| w == b"APIC"));
    }

    #[test]
    fn computes_valid_ogg_crc() {
        assert_eq!(ogg_crc32(b"OggS"), 0x5FB0_A94F);
    }
}
