package com.garlictransfer.android.session

import java.io.File
import java.io.InputStream
import java.io.OutputStream
import java.util.zip.ZipEntry
import java.util.zip.ZipInputStream
import java.util.zip.ZipOutputStream

/**
 * A ZIP of everything the app keeps for the PS5s (GarlicTransfer Enhanced 0.5.0):
 * the downloaded saves and metadata of each console ("profiles/") and the
 * remembered pairings ("pairings/"). Android deletes both with the app, so a
 * reinstall (or the one-time move to the 0.5.0 signing key) needs a copy kept
 * outside the app first. Restoring never overwrites a file that is already
 * there.
 */
object LibraryBackup {
    private val FOLDERS = listOf("profiles", "pairings")
    private const val MARKER = "garlictransfer-enhanced-android-backup.txt"

    data class Result(val files: Int, val skipped: Int)

    /** Writes the backup to [output]; returns the number of files written. */
    fun export(filesDir: File, output: OutputStream): Int {
        var count = 0
        ZipOutputStream(output.buffered()).use { zip ->
            zip.putNextEntry(ZipEntry(MARKER))
            zip.write("GarlicTransfer Enhanced Android backup: profiles/ and pairings/.\n".toByteArray())
            zip.closeEntry()
            for (folder in FOLDERS) {
                val root = File(filesDir, folder)
                if (!root.isDirectory) continue
                root.walkTopDown().filter { it.isFile }.sortedBy { it.path }.forEach { file ->
                    val name = "$folder/" + file.relativeTo(root).invariantSeparatorsPath
                    zip.putNextEntry(ZipEntry(name).apply { time = file.lastModified() })
                    file.inputStream().use { it.copyTo(zip) }
                    zip.closeEntry()
                    count++
                }
            }
        }
        return count
    }

    /**
     * Restores a backup from [input] into [filesDir]. Only "profiles/…" and
     * "pairings/…" entries are taken, never with ".." or an absolute path.
     * Throws when the ZIP is not a backup made by this app.
     */
    fun restore(filesDir: File, input: InputStream): Result {
        var files = 0
        var skipped = 0
        var marked = false
        val base = filesDir.canonicalFile
        ZipInputStream(input.buffered()).use { zip ->
            while (true) {
                val entry = zip.nextEntry ?: break
                val name = entry.name.replace('\\', '/')
                if (name == MARKER) { marked = true; continue }
                if (entry.isDirectory) continue
                val top = name.substringBefore('/')
                val parts = name.split('/')
                if (top !in FOLDERS || parts.any { it.isEmpty() || it == "." || it == ".." } || name.startsWith("/")) {
                    skipped++
                    continue
                }
                val target = File(base, name).canonicalFile
                if (!target.path.startsWith(base.path + File.separator)) { skipped++; continue }
                if (target.exists()) { skipped++; continue }
                target.parentFile?.mkdirs()
                val partial = File(target.path + ".part")
                partial.outputStream().use { zip.copyTo(it) }
                if (!partial.renameTo(target)) { partial.delete(); skipped++; continue }
                files++
            }
        }
        if (!marked) throw IllegalArgumentException("This ZIP is not a GarlicTransfer Enhanced Android backup.")
        return Result(files, skipped)
    }
}
