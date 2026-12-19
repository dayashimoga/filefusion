package com.filefusion.filefusion_mobile

import android.app.Activity
import android.content.Intent
import android.net.Uri
import android.provider.OpenableColumns
import io.flutter.embedding.android.FlutterActivity
import io.flutter.embedding.engine.FlutterEngine
import io.flutter.plugin.common.MethodCall
import io.flutter.plugin.common.MethodChannel
import java.io.File
import java.io.FileOutputStream

/**
 * Android host implementing Storage Access Framework (`ACTION_OPEN_DOCUMENT`)
 * streaming copy into app sandbox cache and Share Sheet export (`PLAT-AND`, `16.2.1`).
 */
class MainActivity : FlutterActivity() {
    companion object {
        private const val CHANNEL = "com.filefusion.mobile/storage"
        private const val REQ_PICK_DOCUMENTS = 4101
        private const val BUFFER_BYTES = 64 * 1024
    }

    private var pendingPickResult: MethodChannel.Result? = null

    override fun configureFlutterEngine(flutterEngine: FlutterEngine) {
        super.configureFlutterEngine(flutterEngine)
        MethodChannel(flutterEngine.dartExecutor.binaryMessenger, CHANNEL)
            .setMethodCallHandler { call, result -> handleMethodCall(call, result) }
    }

    private fun handleMethodCall(call: MethodCall, result: MethodChannel.Result) {
        when (call.method) {
            "pickDocuments" -> launchDocumentPicker(call, result)
            "stageScopedUri" -> {
                val uriText = call.argument<String>("uri")
                val preferredName = call.argument<String>("displayName")
                if (uriText.isNullOrBlank()) {
                    result.error("FF-ERR-ARG", "Missing uri argument", null)
                    return
                }
                try {
                    val stagedPath = stageUriToCache(Uri.parse(uriText), preferredName)
                    result.success(stagedPath)
                } catch (err: Exception) {
                    result.error("FF-ERR-IO", err.message, null)
                }
            }
            "exportToShareSheet" -> {
                val path = call.argument<String>("filePath")
                val mime = call.argument<String>("mimeType") ?: "application/octet-stream"
                val subject = call.argument<String>("subject")
                if (path.isNullOrBlank()) {
                    result.error("FF-ERR-ARG", "Missing filePath argument", null)
                    return
                }
                val file = File(path)
                if (!file.exists()) {
                    result.error("FF-ERR-IO-NOT-FOUND", "File does not exist: $path", null)
                    return
                }
                val sendIntent = Intent(Intent.ACTION_SEND).apply {
                    type = mime
                    putExtra(Intent.EXTRA_STREAM, Uri.fromFile(file))
                    if (!subject.isNullOrBlank()) putExtra(Intent.EXTRA_SUBJECT, subject)
                    addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
                }
                startActivity(Intent.createChooser(sendIntent, "Share via"))
                result.success(true)
            }
            else -> result.notImplemented()
        }
    }

    private fun launchDocumentPicker(call: MethodCall, result: MethodChannel.Result) {
        if (pendingPickResult != null) {
            result.error("FF-ERR-BUSY", "Document picker already open", null)
            return
        }
        val allowMultiple = call.argument<Boolean>("allowMultiple") ?: true
        val mimeTypes = call.argument<List<String>>("mimeTypes") ?: listOf("*/*")
        val intent = Intent(Intent.ACTION_OPEN_DOCUMENT).apply {
            addCategory(Intent.CATEGORY_OPENABLE)
            type = if (mimeTypes.size == 1) mimeTypes[0] else "*/*"
            if (mimeTypes.size > 1) putExtra(Intent.EXTRA_MIME_TYPES, mimeTypes.toTypedArray())
            putExtra(Intent.EXTRA_ALLOW_MULTIPLE, allowMultiple)
            addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
        }
        pendingPickResult = result
        @Suppress("DEPRECATION")
        startActivityForResult(intent, REQ_PICK_DOCUMENTS)
    }

    @Deprecated("Deprecated in Java")
    override fun onActivityResult(requestCode: Int, resultCode: Int, data: Intent?) {
        super.onActivityResult(requestCode, resultCode, data)
        if (requestCode != REQ_PICK_DOCUMENTS) return
        val callback = pendingPickResult ?: return
        pendingPickResult = null

        if (resultCode != Activity.RESULT_OK || data == null) {
            callback.success(emptyList<String>())
            return
        }

        try {
            val stagedPaths = mutableListOf<String>()
            val clip = data.clipData
            if (clip != null) {
                for (i in 0 until clip.itemCount) {
                    val uri = clip.getItemAt(i).uri ?: continue
                    stagedPaths.add(stageUriToCache(uri, null))
                }
            } else {
                data.data?.let { stagedPaths.add(stageUriToCache(it, null)) }
            }
            callback.success(stagedPaths)
        } catch (err: Exception) {
            callback.error("FF-ERR-IO", err.message, null)
        }
    }

    private fun stageUriToCache(uri: Uri, preferredName: String?): String {
        val displayName = sanitizeFileName(preferredName ?: queryDisplayName(uri))
        val targetDir = File(cacheDir, "ff_staged").apply { mkdirs() }
        val targetFile = File(targetDir, displayName)
        contentResolver.openInputStream(uri)?.use { input ->
            FileOutputStream(targetFile).use { output ->
                val buffer = ByteArray(BUFFER_BYTES)
                while (true) {
                    val read = input.read(buffer)
                    if (read <= 0) break
                    output.write(buffer, 0, read)
                }
            }
        } ?: throw IllegalStateException("Unable to open stream for URI: $uri")
        return targetFile.absolutePath
    }

    private fun queryDisplayName(uri: Uri): String {
        contentResolver.query(uri, arrayOf(OpenableColumns.DISPLAY_NAME), null, null, null)?.use { cursor ->
            if (cursor.moveToFirst()) {
                val idx = cursor.getColumnIndex(OpenableColumns.DISPLAY_NAME)
                if (idx >= 0) return cursor.getString(idx)
            }
        }
        return uri.lastPathSegment ?: "staged_${System.currentTimeMillis()}"
    }

    private fun sanitizeFileName(raw: String): String {
        val base = raw.substringAfterLast('/').substringAfterLast('\\')
        return base.ifBlank { "staged_${System.currentTimeMillis()}" }.replace("..", "_")
    }
}
