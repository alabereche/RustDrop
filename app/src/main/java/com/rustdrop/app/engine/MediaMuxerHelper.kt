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
            if (videoTrackIdx < 0 || audioTrackIdx < 0) return false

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

            copySamples(videoExtractor, muxer, outVideoTrack, buffer, bufferInfo, 0L, Long.MAX_VALUE)
            copySamples(audioExtractor, muxer, outAudioTrack, buffer, bufferInfo, 0L, Long.MAX_VALUE)

            muxer.stop()
            outputFile.exists() && outputFile.length() > 0L
        } catch (_: Throwable) {
            outputFile.delete()
            false
        } finally {
            runCatching { muxer?.release() }
            runCatching { videoExtractor.release() }
            runCatching { audioExtractor.release() }
        }
    }

    /**
     * Losslessly trims an MP4/M4A/WebM file between startSec and endSec using Android MediaExtractor + MediaMuxer.
     */
    fun trimMedia(
        inputPath: String,
        outputPath: String,
        startSec: Long?,
        endSec: Long?,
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

        val extractor = MediaExtractor()
        var muxer: MediaMuxer? = null
        return try {
            extractor.setDataSource(inputPath)
            val startUs = (startSec ?: 0L).coerceAtLeast(0L) * 1_000_000L
            val endUs = if (endSec != null && endSec > (startSec ?: 0L)) {
                endSec * 1_000_000L
            } else {
                Long.MAX_VALUE
            }

            muxer = MediaMuxer(outputPath, formatFlag)
            val trackMap = mutableMapOf<Int, Int>()
            var maxSize = 512 * 1024

            for (i in 0 until extractor.trackCount) {
                val fmt = extractor.getTrackFormat(i)
                val mime = fmt.getString(MediaFormat.KEY_MIME) ?: continue
                if (mime.startsWith("video/") || mime.startsWith("audio/")) {
                    extractor.selectTrack(i)
                    trackMap[i] = muxer.addTrack(fmt)
                    maxSize = maxOf(maxSize, getMaxInputSize(fmt))
                }
            }

            if (trackMap.isEmpty()) return false
            muxer.start()
            if (startUs > 0L) {
                extractor.seekTo(startUs, MediaExtractor.SEEK_TO_PREVIOUS_SYNC)
            }

            val buffer = ByteBuffer.allocateDirect(maxSize)
            val info = MediaCodec.BufferInfo()
            var basePts: Long? = null

            while (true) {
                buffer.clear()
                val sampleSize = extractor.readSampleData(buffer, 0)
                if (sampleSize < 0) break
                val pts = extractor.sampleTime
                if (pts > endUs) break
                if (basePts == null) basePts = pts.coerceAtLeast(0L)
                val trackIdx = extractor.sampleTrackIndex
                val outIdx = trackMap[trackIdx]
                if (outIdx != null) {
                    info.offset = 0
                    info.size = sampleSize
                    info.presentationTimeUs = (pts - (basePts ?: 0L)).coerceAtLeast(0L)
                    info.flags = extractor.sampleFlags
                    muxer.writeSampleData(outIdx, buffer, info)
                }
                extractor.advance()
            }

            muxer.stop()
            outputFile.exists() && outputFile.length() > 0L
        } catch (_: Throwable) {
            outputFile.delete()
            false
        } finally {
            runCatching { muxer?.release() }
            runCatching { extractor.release() }
        }
    }

    /**
     * Save file into hidden app-internal Private Vault with `.nomedia` (never scanned by Gallery!).
     */
    fun saveToPrivateVault(
        context: Context,
        sourceFile: File,
        displayName: String,
        ext: String
    ): Pair<String, Uri?> {
        val vaultDir = File(context.filesDir, "private_vault").apply { mkdirs() }
        val noMedia = File(vaultDir, ".nomedia")
        if (!noMedia.exists()) runCatching { noMedia.createNewFile() }

        val finalName = if (displayName.endsWith(".$ext", ignoreCase = true)) {
            displayName
        } else {
            "$displayName.$ext"
        }
        val target = File(vaultDir, "${System.currentTimeMillis()}_$finalName")
        sourceFile.copyTo(target, overwrite = true)
        sourceFile.delete()
        return Pair(target.absolutePath, Uri.fromFile(target))
    }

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
            "srt", "vtt", "txt" -> "text/plain"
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

    fun publishThumbnailToGallery(
        context: Context,
        sourceFile: File,
        displayName: String
    ): Pair<String, Uri?> {
        val finalName = if (displayName.endsWith(".jpg", ignoreCase = true)) {
            displayName
        } else {
            "$displayName.jpg"
        }
        return if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
            try {
                val values = ContentValues().apply {
                    put(MediaStore.Images.Media.DISPLAY_NAME, finalName)
                    put(MediaStore.Images.Media.MIME_TYPE, "image/jpeg")
                    put(
                        MediaStore.Images.Media.RELATIVE_PATH,
                        "${Environment.DIRECTORY_PICTURES}/RustDrop"
                    )
                    put(MediaStore.Images.Media.IS_PENDING, 1)
                }
                val resolver = context.contentResolver
                val uri = resolver.insert(MediaStore.Images.Media.EXTERNAL_CONTENT_URI, values)
                if (uri != null) {
                    resolver.openOutputStream(uri)?.use { out ->
                        FileInputStream(sourceFile).use { input -> input.copyTo(out) }
                    }
                    values.clear()
                    values.put(MediaStore.Images.Media.IS_PENDING, 0)
                    resolver.update(uri, values, null, null)
                    sourceFile.delete()
                    Pair("${Environment.DIRECTORY_PICTURES}/RustDrop/$finalName", uri)
                } else {
                    Pair(sourceFile.absolutePath, null)
                }
            } catch (_: Throwable) {
                Pair(sourceFile.absolutePath, null)
            }
        } else {
            val dir = File(
                Environment.getExternalStoragePublicDirectory(Environment.DIRECTORY_PICTURES),
                "RustDrop"
            ).apply { mkdirs() }
            val target = File(dir, finalName)
            sourceFile.copyTo(target, overwrite = true)
            sourceFile.delete()
            Pair(target.absolutePath, Uri.fromFile(target))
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
        bufferInfo: MediaCodec.BufferInfo,
        startUs: Long,
        endUs: Long
    ) {
        if (startUs > 0L) extractor.seekTo(startUs, MediaExtractor.SEEK_TO_PREVIOUS_SYNC)
        while (true) {
            buffer.clear()
            val sampleSize = extractor.readSampleData(buffer, 0)
            if (sampleSize < 0) break
            val pts = extractor.sampleTime
            if (pts > endUs) break

            bufferInfo.offset = 0
            bufferInfo.size = sampleSize
            bufferInfo.presentationTimeUs = (pts - startUs).coerceAtLeast(0L)
            bufferInfo.flags = extractor.sampleFlags

            muxer.writeSampleData(trackIndex, buffer, bufferInfo)
            extractor.advance()
        }
    }
}
