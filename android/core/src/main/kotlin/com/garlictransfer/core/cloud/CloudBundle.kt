package com.garlictransfer.core.cloud

import com.garlictransfer.core.DtException
import com.garlictransfer.core.Titles
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.contentOrNull
import kotlinx.serialization.json.longOrNull
import kotlinx.serialization.json.put
import java.io.File
import java.io.InputStream
import java.io.OutputStream
import java.nio.ByteBuffer
import java.security.MessageDigest

/**
 * The backups of GarlicSaves (.gsbackup, "GS1!"), the same file as on PC and
 * iOS: the size of a JSON header, the header (game, hash of the account, name
 * and size of each save), the saves, and the SHA-256 of all of it.
 */
object CloudBundle {
    const val MAX = 25_000_000_000L
    private const val MAX_HEADER = 1024 * 1024
    private const val MAX_FILES = 2048
    private val MAGIC = "GS1!".toByteArray()
    private val TITLE = Regex("(?:PPSA|CUSA)[0-9]{5}")
    private val ACCOUNT = Regex("[0-9a-f]{16}")

    data class Slot(val name: String, val size: Long)
    data class Header(val title: String, val owner: String, val files: List<Slot>)

    fun isTitle(title: String): Boolean = TITLE.matches(title)

    private fun sha256(): MessageDigest = MessageDigest.getInstance("SHA-256")

    fun owner(account: String): String = sha256().digest(account.lowercase().toByteArray()).joinToString("") { "%02x".format(it) }

    /** A name that stays in its folder and is a save, on every system. */
    fun safeName(name: String): Boolean = name.isNotEmpty() && name.length <= 255 && !name.startsWith('.') && !name.endsWith(' ') && !name.endsWith('.') &&
        name.none { it < ' ' || it in "/\\:*?\"<>|" }

    /** The name of a backup on GarlicSaves: "Astro Bot - PPSA21567.gsbackup". */
    fun backupName(title: String): String {
        val name = Titles.name(title)?.map { if (it < ' ' || it in "\\/:*?\"<>|") ' ' else it }?.joinToString("")
            ?.split(' ')?.filter(String::isNotEmpty)?.joinToString(" ")?.take(80)?.trim()
        return if (name.isNullOrEmpty()) "$title.gsbackup" else "$name - $title.gsbackup"
    }

    private fun check(header: Header): Long {
        if (header.files.isEmpty() || header.files.size > MAX_FILES) throw DtException("Invalid number of backup files.")
        val names = HashSet<String>()
        var total = 0L
        for (file in header.files) {
            if (!safeName(file.name) || !names.add(file.name.lowercase()) || file.size <= 0 || file.size > MAX - total) {
                throw DtException("Invalid backup name or size.")
            }
            total += file.size
        }
        return total
    }

    private fun copy(input: InputStream, output: OutputStream, size: Long, hash: MessageDigest, cancelled: () -> Boolean) {
        val block = ByteArray(256 * 1024)
        var left = size
        while (left > 0) {
            if (cancelled()) throw DtException("Cancelled.")
            val count = input.read(block, 0, minOf(left, block.size.toLong()).toInt())
            if (count < 0) throw DtException("Incorrect backup length.")
            output.write(block, 0, count)
            hash.update(block, 0, count)
            left -= count
        }
    }

    fun pack(account: String, title: String, files: List<File>, target: File, cancelled: () -> Boolean = { false }) {
        if (!ACCOUNT.matches(account.lowercase()) || !isTitle(title)) throw DtException("Select saves from a recognized account and game.")
        val header = Header(title, owner(account), files.map { Slot(it.name, it.length()) })
        val total = check(header)
        val text = buildJsonObject {
            put("title", header.title)
            put("owner", header.owner)
            put("files", JsonArray(header.files.map { slot -> buildJsonObject { put("name", slot.name); put("size", slot.size) } }))
        }.toString().toByteArray()
        if (text.size > MAX_HEADER || total + text.size + 40 > MAX) throw DtException("This backup exceeds the 25 GB limit.")
        val hash = sha256()
        target.outputStream().buffered().use { output ->
            for (bytes in listOf(MAGIC + ByteBuffer.allocate(4).putInt(text.size).array(), text)) {
                hash.update(bytes)
                output.write(bytes)
            }
            for ((file, slot) in files.zip(header.files)) file.inputStream().use { copy(it, output, slot.size, hash, cancelled) }
            output.write(hash.digest())
        }
    }

    private fun exactly(input: InputStream, size: Int): ByteArray {
        val bytes = ByteArray(size)
        var at = 0
        while (at < size) {
            val count = input.read(bytes, at, size - at)
            if (count < 0) throw DtException("This file is not a GarlicTransfer backup.")
            at += count
        }
        return bytes
    }

    /** Writes the saves of a backup of [title] made for one of [accounts] in [folder]: the account and the files. */
    fun unpack(accounts: List<String>, title: String, file: File, folder: File, cancelled: () -> Boolean = { false }): Pair<String, List<File>> {
        file.inputStream().buffered().use { input ->
            val start = exactly(input, 8)
            val length = ByteBuffer.wrap(start, 4, 4).int
            if (!start.copyOf(4).contentEquals(MAGIC) || length !in 1..MAX_HEADER) throw DtException("This file is not a GarlicTransfer backup.")
            val text = exactly(input, length)
            val json = runCatching { Json.parseToJsonElement(String(text)) as JsonObject }.getOrElse { throw DtException("This file is not a GarlicTransfer backup.") }
            fun string(from: JsonObject, key: String) = (from[key] as? JsonPrimitive)?.contentOrNull.orEmpty()
            val header = Header(string(json, "title"), string(json, "owner"), (json["files"] as? JsonArray).orEmpty().map {
                val slot = it as? JsonObject ?: throw DtException("Invalid backup name or size.")
                Slot(string(slot, "name"), (slot["size"] as? JsonPrimitive)?.longOrNull ?: 0)
            })
            val account = accounts.firstOrNull { owner(it) == header.owner }?.takeIf { header.title == title }
                ?: throw DtException("This backup belongs to another game or PS5 account.")
            if (check(header) + length + 40 != file.length()) throw DtException("Incorrect backup length.")
            val hash = sha256()
            hash.update(start)
            hash.update(text)
            folder.mkdirs()
            val written = header.files.map { slot ->
                File(folder, slot.name).also { target -> target.outputStream().use { copy(input, it, slot.size, hash, cancelled) } }
            }
            if (!exactly(input, 32).contentEquals(hash.digest())) {
                written.forEach(File::delete)
                throw DtException("Backup integrity check failed.")
            }
            return account to written
        }
    }
}
