package dev.ollo.app.storage

import android.content.ClipData
import android.content.ContentResolver
import android.content.Context
import android.content.Intent
import android.net.Uri
import android.provider.OpenableColumns
import androidx.core.content.FileProvider
import java.io.File
import java.io.FileOutputStream
import java.io.IOException
import java.io.InputStream
import java.nio.file.Files
import java.nio.file.StandardCopyOption.ATOMIC_MOVE
import java.nio.file.StandardCopyOption.REPLACE_EXISTING
import java.util.Locale
import java.util.Properties
import java.util.UUID
import uniffi.ollo_ffi.FfiShelfEntry

internal const val MAX_SHELF_FILE_BYTES = 100L * 1024 * 1024
internal const val MAX_SHELF_ITEMS = 24

private val reservedStem = Regex("(?i)(CON|PRN|AUX|NUL|CONIN\\$|CONOUT\\$|(?:COM|LPT)[0-9¹²³])")
private val extensionPattern = Regex("[a-zA-Z0-9]{1,12}")
private val shelfFilename = Regex("[0-9a-f]{8}(?:-[0-9a-f]{4}){3}-[0-9a-f]{12}(?:\\.[a-zA-Z0-9]{1,12})?")

internal fun sanitizeAndroidShelfFilename(raw: String): String? {
    if (raw.codePointCount(0, raw.length) > 200) return null
    if (raw.any { it.isISOControl() || it in "/\\:<>\"|?*" }) return null
    val name = raw.trim()
    if (name.isEmpty() || name == "." || ".." in name || name.endsWith('.')) return null
    if (reservedStem.matches(name.substringBefore('.').trimEnd())) return null
    return name
}

internal fun formatBytesCompact(bytes: Long): String =
    when {
        bytes < 1024 -> "$bytes B"
        bytes < 1024 * 1024 -> String.format(Locale.ROOT, "%.1f KB", bytes / 1024.0)
        bytes < 1024 * 1024 * 1024 -> String.format(Locale.ROOT, "%.1f MB", bytes / (1024.0 * 1024))
        else -> String.format(Locale.ROOT, "%.1f GB", bytes / (1024.0 * 1024 * 1024))
    }

internal class OlloStorageRepository(private val filesDir: File) {
    private val shelfDir = File(filesDir, "shelf")
    private val indexFile = File(filesDir, "shelf.properties")

    fun loadConfig(): String = readText("config.json")

    fun loadNotes(): String = readText("notes.txt")

    fun saveConfig(json: String) = saveText("config.json", json)

    fun saveNotes(text: String) = saveText("notes.txt", text)

    fun loadShelfIndex(): List<FfiShelfEntry> {
        if (!indexFile.isFile) return emptyList()
        val index = Properties().apply { indexFile.inputStream().use(::load) }
        return (0 until MAX_SHELF_ITEMS).mapNotNull { position ->
            val id = index.getProperty("$position.id") ?: return@mapNotNull null
            val name = sanitizeAndroidShelfFilename(index.getProperty("$position.name", "")) ?: return@mapNotNull null
            val path = index.getProperty("$position.path", "")
            val file = resolveShelfFile(path)?.takeIf(File::isFile) ?: return@mapNotNull null
            val bytes = file.length()
            if (bytes > MAX_SHELF_FILE_BYTES) return@mapNotNull null
            FfiShelfEntry(id, name, path, bytes.toULong(), index.getProperty("$position.mime", "*/*"))
        }.distinctBy(FfiShelfEntry::id)
    }

    fun saveShelfIndex(entries: List<FfiShelfEntry>) {
        val index = Properties()
        entries.forEachIndexed { position, entry ->
            index.setProperty("$position.id", entry.id)
            index.setProperty("$position.name", entry.displayName)
            index.setProperty("$position.path", entry.safeRelPath)
            index.setProperty("$position.mime", entry.mimeHint)
        }
        writeAtomic(indexFile) { index.store(it, null) }
    }

    fun discardInterruptedCopies(entries: List<FfiShelfEntry>) {
        val root = shelfRoot() ?: return
        val indexed = entries.mapTo(mutableSetOf(), FfiShelfEntry::safeRelPath)
        for (file in root.listFiles().orEmpty()) {
            if (file.name !in indexed && shelfFilename.matches(file.name)) {
                resolveShelfFile(file.name)?.takeIf(File::isFile)?.let { Files.deleteIfExists(it.toPath()) }
            }
        }
        filesDir.listFiles { _, name -> name.startsWith("shelf-") && name.endsWith(".tmp") }
            .orEmpty().forEach { Files.deleteIfExists(it.toPath()) }
    }

    fun stageSharedUri(resolver: ContentResolver, uri: Uri): FfiShelfEntry? {
        if (uri.scheme != ContentResolver.SCHEME_CONTENT) return null
        val name = resolver.query(uri, arrayOf(OpenableColumns.DISPLAY_NAME, OpenableColumns.SIZE), null, null, null)
            ?.use { cursor ->
                if (!cursor.moveToFirst()) return null
                val size = cursor.getColumnIndex(OpenableColumns.SIZE)
                if (size >= 0 && !cursor.isNull(size) && cursor.getLong(size) > MAX_SHELF_FILE_BYTES) return null
                val displayName = cursor.getColumnIndex(OpenableColumns.DISPLAY_NAME)
                if (displayName >= 0) cursor.getString(displayName) else null
            } ?: return null
        return stageShelfFile(name, resolver.getType(uri) ?: "*/*") { resolver.openInputStream(uri) }
    }

    fun stageShelfFile(rawName: String, mimeType: String, open: () -> InputStream?): FfiShelfEntry? {
        val name = sanitizeAndroidShelfFilename(rawName) ?: return null
        val id = UUID.randomUUID().toString()
        val extension = name.substringAfterLast('.', "").takeIf(extensionPattern::matches)
        val path = if (extension == null) id else "$id.$extension"
        val target = resolveShelfFile(path) ?: return null
        if (!shelfDir.isDirectory && !shelfDir.mkdir()) throw IOException("Could not create the shelf")

        // An incomplete copy is outside the FileProvider root.
        val temp = File.createTempFile("shelf-", ".tmp", filesDir)
        try {
            val input = open() ?: return null
            val bytes = input.use { stream ->
                FileOutputStream(temp).use { output ->
                    val buffer = ByteArray(DEFAULT_BUFFER_SIZE)
                    var total = 0L
                    while (true) {
                        val remaining = MAX_SHELF_FILE_BYTES - total
                        val count = stream.read(buffer, 0, minOf(buffer.size.toLong(), remaining + 1).toInt())
                        if (count < 0) break
                        if (count == 0) throw IOException("Shelf input stream did not advance")
                        total += count
                        if (total > MAX_SHELF_FILE_BYTES) return null
                        output.write(buffer, 0, count)
                    }
                    output.fd.sync()
                    total
                }
            }
            Files.move(temp.toPath(), target.toPath(), ATOMIC_MOVE)
            return FfiShelfEntry(id, name, path, bytes.toULong(), mimeType)
        } finally {
            Files.deleteIfExists(temp.toPath())
        }
    }

    fun resolveShelfFile(path: String): File? {
        if (sanitizeAndroidShelfFilename(path) != path) return null
        val root = shelfRoot() ?: return null
        val candidate = File(root, path)
        if (Files.isSymbolicLink(candidate.toPath())) return null
        val canonical = if (candidate.exists()) candidate.toPath().toRealPath().toFile() else candidate.canonicalFile
        return canonical.takeIf { it == candidate && it.path.startsWith(root.path + File.separator) }
    }

    private fun shelfRoot(): File? {
        if (Files.isSymbolicLink(shelfDir.toPath())) return null
        val parent = filesDir.toPath().toRealPath().toFile()
        val root = if (shelfDir.exists()) shelfDir.toPath().toRealPath().toFile() else shelfDir.canonicalFile
        return root.takeIf { it == File(parent, shelfDir.name) }
    }

    fun deleteShelfFile(entry: FfiShelfEntry): Boolean {
        val file = resolveShelfFile(entry.safeRelPath) ?: return false
        return !file.exists() || (file.isFile && file.delete())
    }

    fun createShareIntent(context: Context, entry: FfiShelfEntry): Intent? {
        val file = resolveShelfFile(entry.safeRelPath)?.takeIf(File::isFile) ?: return null
        val uri = FileProvider.getUriForFile(context, "${context.packageName}.fileprovider", file, entry.displayName)
        val send = Intent(Intent.ACTION_SEND).apply {
            type = entry.mimeHint
            putExtra(Intent.EXTRA_STREAM, uri)
            clipData = ClipData.newRawUri(entry.displayName, uri)
            addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
        }
        return Intent.createChooser(send, null)
    }

    private fun readText(name: String): String {
        val file = File(filesDir, name)
        return if (file.isFile) file.readText() else ""
    }

    private fun saveText(name: String, text: String) =
        writeAtomic(File(filesDir, name)) { it.write(text.toByteArray(Charsets.UTF_8)) }

    private fun writeAtomic(target: File, write: (FileOutputStream) -> Unit) {
        val temp = File(filesDir, "${target.name}.tmp")
        try {
            FileOutputStream(temp).use { output ->
                write(output)
                output.flush()
                output.fd.sync()
            }
            Files.move(temp.toPath(), target.toPath(), ATOMIC_MOVE, REPLACE_EXISTING)
        } finally {
            Files.deleteIfExists(temp.toPath())
        }
    }
}
