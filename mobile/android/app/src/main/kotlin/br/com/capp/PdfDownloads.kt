package br.com.capp

import android.content.ContentResolver
import android.content.ContentValues
import android.os.Build
import android.os.Environment
import android.provider.MediaStore
import io.flutter.plugin.common.MethodCall
import io.flutter.plugin.common.MethodChannel
import java.io.IOException

/** Grava comprovantes na pasta compartilhada de downloads da instalação Android. */
internal class PdfDownloads(private val resolver: ContentResolver) : MethodChannel.MethodCallHandler {
    override fun onMethodCall(call: MethodCall, result: MethodChannel.Result) {
        if (call.method != "save") {
            result.notImplemented()
            return
        }
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.Q) {
            result.success(false)
            return
        }

        val name = call.argument<String>("name")
        val bytes = call.argument<ByteArray>("bytes")
        if (name == null || !name.endsWith(".pdf", ignoreCase = true) ||
            '/' in name || '\\' in name || bytes == null || bytes.isEmpty()
        ) {
            result.error("invalid_pdf_download", "Nome ou conteúdo do PDF inválido.", null)
            return
        }

        try {
            save(name, bytes)
            result.success(true)
        } catch (_: Exception) {
            result.error("pdf_save_failed", "Não foi possível salvar o PDF em Downloads.", null)
        }
    }

    @androidx.annotation.RequiresApi(Build.VERSION_CODES.Q)
    private fun save(name: String, bytes: ByteArray) {
        val metadata = ContentValues().apply {
            put(MediaStore.Downloads.DISPLAY_NAME, name)
            put(MediaStore.Downloads.MIME_TYPE, "application/pdf")
            put(MediaStore.Downloads.RELATIVE_PATH, "${Environment.DIRECTORY_DOWNLOADS}/CApp")
            put(MediaStore.Downloads.IS_PENDING, 1)
        }
        val uri = resolver.insert(MediaStore.Downloads.EXTERNAL_CONTENT_URI, metadata)
            ?: throw IOException("Falha ao criar o arquivo")

        try {
            val stream = resolver.openOutputStream(uri, "w")
                ?: throw IOException("Falha ao abrir o arquivo")
            stream.use { it.write(bytes) }

            val completed = ContentValues().apply {
                put(MediaStore.Downloads.IS_PENDING, 0)
            }
            if (resolver.update(uri, completed, null, null) != 1) {
                throw IOException("Falha ao publicar o arquivo")
            }
        } catch (error: Exception) {
            runCatching { resolver.delete(uri, null, null) }
            throw error
        }
    }
}
