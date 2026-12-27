package com.rustdrop.app.engine

import android.content.ContentValues
import android.content.Context
import android.media.MediaCodec
import android.media.MediaExtractor
import android.media.MediaFormat
import android.media.MediaMuxer
import android.net.Uri
import android.os.Build
import android.os.Environment
import android.provider.MediaStore
import java.io.File
import java.io.FileInputStream
import java.nio.ByteBuffer

object MediaMuxerHelper {

    /**
     * Losslessly muxes adaptive video + audio files into one playable MP4/WebM using Android's
     * hardware-accelerated MediaMuxer (zero FFmpeg bloat, 0.5-2s merge time).
     */
    fun muxVideoAndAudio(
        videoPath: String,
        audioPath: String,
        outputPath: String,
        ext: String
    ): Boolean {
        val outputFile = File(outputPath)
        outputFile.parentFile?.mkdirs()
        if (outputFile.exists()) outputFile.delete()

        val formatFlag = if (ext.equals("webm", ignoreCase = true)) {
            MediaMuxer.OutputFormat.MUXER_OUTPUT_WEBM
        } else {
            MediaMuxer.OutputFormat.MUXER_OUTPUT_MPEG_4
        }

        val videoExtractor = MediaExtractor()
        val audioExtractor = MediaExtractor()
        var muxer: MediaMuxer? = null

        return try {
            videoExtractor.setDataSource(videoPath)
            audioExtractor.setDataSource(audioPath)

            val videoTrackIdx = findTrack(videoExtractor, "video/")
            val audioTrackIdx = findTrack(audioExtractor, "audio/")
            if (videoTrackIdx < 0 || audioTrackIdx < 0) {
                return false
            }

            videoExtractor.selectTrack(videoTrackIdx)
            audioExtractor.selectTrack(audioTrackIdx)

            val videoFormat = videoExtractor.getTrackFormat(videoTrackIdx)
            val audioFormat = audioExtractor.getTrackFormat(audioTrackIdx)

            muxer = MediaMuxer(outputPath, formatFlag)
            val outVideoTrack = muxer.addTrack(videoFormat)
            val outAudioTrack = muxer.addTrack(audioFormat)
            muxer.start()

            val maxSize = maxOf(
                getMaxInputSize(videoFormat),
                getMaxInputSize(audioFormat),
                1024 * 1024
            )
            val buffer = ByteBuffer.allocateDirect(maxSize)
            val bufferInfo = MediaCodec.BufferInfo()

            copySamples(videoExtractor, muxer, outVideoTrack, buffer, bufferInfo)
            copySamples(audioExtractor, muxer, outAudioTrack, buffer, bufferInfo)

            muxer.stop()
            outputFile.exists() && outputFile.length() > 0L
        } catch (t: Throwable) {
            outputFile.delete()
            false
        } finally {
            runCatching { muxer?.release() }
            runCatching { videoExtractor.release() }
            runCatching { audioExtractor.release() }
        }
    }

    /**
     * Copies final media file into public `Downloads/RustDrop/` via MediaStore (Android 10+)
     * or direct external directory (Android 7-9) so it appears immediately in Gallery & Files.
     */
    fun publishToDownloads(
        context: Context,
        sourceFile: File,
        displayName: String,
        ext: String,
        isAudio: Boolean
    ): Pair<String, Uri?> {
        val mime = when (ext.lowercase()) {
            "mp4" -> "video/mp4"
            "webm" -> if (isAudio) "audio/webm" else "video/webm"
            "m4a" -> "audio/mp4"
            "mp3" -> "audio/mpeg"
            "ogg", "opus" -> "audio/ogg"
            "wav" -> "audio/wav"
            "mkv" -> "video/x-matroska"
            else -> if (isAudio) "audio/*" else "video/*"
        }

        val finalName = if (displayName.endsWith(".$ext", ignoreCase = true)) {
            displayName
        } else {
            "$displayName.$ext"
        }

        return if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
            try {
                val values = ContentValues().apply {
                    put(MediaStore.Downloads.DISPLAY_NAME, finalName)
                    put(MediaStore.Downloads.MIME_TYPE, mime)
                    put(
                        MediaStore.Downloads.RELATIVE_PATH,
                        "${Environment.DIRECTORY_DOWNLOADS}/RustDrop"
                    )
                    put(MediaStore.Downloads.IS_PENDING, 1)
                }
                val resolver = context.contentResolver
                val uri = resolver.insert(MediaStore.Downloads.EXTERNAL_CONTENT_URI, values)
                if (uri != null) {
                    resolver.openOutputStream(uri)?.use { out ->
                        FileInputStream(sourceFile).use { input ->
                            input.copyTo(out, bufferSize = 64 * 1024)
                        }
                    }
                    values.clear()
                    values.put(MediaStore.Downloads.IS_PENDING, 0)
                    resolver.update(uri, values, null, null)
                    sourceFile.delete()
                    Pair("${Environment.DIRECTORY_DOWNLOADS}/RustDrop/$finalName", uri)
                } else {
                    Pair(sourceFile.absolutePath, null)
                }
            } catch (_: Throwable) {
                Pair(sourceFile.absolutePath, null)
            }
        } else {
            try {
                val dir = File(
                    Environment.getExternalStoragePublicDirectory(Environment.DIRECTORY_DOWNLOADS),
                    "RustDrop"
                )
                dir.mkdirs()
                val target = File(dir, finalName)
                sourceFile.copyTo(target, overwrite = true)
                sourceFile.delete()
                Pair(target.absolutePath, Uri.fromFile(target))
            } catch (_: Throwable) {
                Pair(sourceFile.absolutePath, null)
            }
        }
    }

    private fun findTrack(extractor: MediaExtractor, prefix: String): Int {
        for (i in 0 until extractor.trackCount) {
            val mime = extractor.getTrackFormat(i).getString(MediaFormat.KEY_MIME) ?: continue
            if (mime.startsWith(prefix)) return i
        }
        return -1
    }

    private fun getMaxInputSize(format: MediaFormat): Int {
        return if (format.containsKey(MediaFormat.KEY_MAX_INPUT_SIZE)) {
            format.getInteger(MediaFormat.KEY_MAX_INPUT_SIZE)
        } else {
            512 * 1024
        }
    }

    private fun copySamples(
        extractor: MediaExtractor,
        muxer: MediaMuxer,
        trackIndex: Int,
        buffer: ByteBuffer,
        bufferInfo: MediaCodec.BufferInfo
    ) {
        while (true) {
            buffer.clear()
            val sampleSize = extractor.readSampleData(buffer, 0)
            if (sampleSize < 0) break

            bufferInfo.offset = 0
            bufferInfo.size = sampleSize
            bufferInfo.presentationTimeUs = extractor.sampleTime.coerceAtLeast(0L)
            bufferInfo.flags = extractor.sampleFlags

            muxer.writeSampleData(trackIndex, buffer, bufferInfo)
            extractor.advance()
        }
    }
}
