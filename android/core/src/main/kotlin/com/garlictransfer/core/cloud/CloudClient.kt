package com.garlictransfer.core.cloud

import com.garlictransfer.core.DtException
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.booleanOrNull
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.contentOrNull
import kotlinx.serialization.json.longOrNull
import kotlinx.serialization.json.put
import java.io.File
import java.io.InputStream
import java.io.OutputStream
import java.net.HttpURLConnection
import java.net.URI
import java.net.URL

data class CloudBackup(val id: String, val name: String, val title: String, val size: Long, val created: String, val ready: Boolean) {
    /** Made by the app: the others were added on the website and are only saved as a file. */
    val restorable: Boolean get() = name.endsWith(".gsbackup") && CloudBundle.isTitle(title)
}

/** What the Library shows of the cloud: a reason, always. */
sealed interface CloudState {
    data object Loading : CloudState
    data object SignedOut : CloudState
    data object OtherServer : CloudState
    /** GarlicSaves knows no cloud for this installation. */
    data object Missing : CloudState
    data class Refused(val message: String) : CloudState
    data class Failed(val message: String) : CloudState
    /** [member]: the Priority Queue gives 25 GB. */
    data class Ready(val member: Boolean, val used: Long, val backups: List<CloudBackup>) : CloudState
}

/** The cloud backups of GarlicSaves, with the key of this installation. */
class CloudClient private constructor(private val origin: String, private val key: String, private val installation: String) {

    private class Refusal(message: String) : DtException(message)

    companion object {
        /** Supporters can be sent from one address to the other. */
        private val HOSTS = listOf("https://garlicsaves.com", "https://supporter.garlicsaves.com")
        private const val PART = 32L * 1024 * 1024
        private val ID = Regex("[0-9a-f]{32}")

        fun signedIn(key: String, installation: String): Boolean = key.isNotBlank() && installation.isNotBlank()

        fun of(server: String, key: String, installation: String): CloudClient? {
            val origin = server.trim().trimEnd('/').lowercase()
            if (origin !in HOSTS || !signedIn(key, installation)) return null
            return CloudClient(origin, key.trim(), installation.trim())
        }

        fun state(server: String, key: String, installation: String): CloudState {
            val client = of(server, key, installation) ?: return if (signedIn(key, installation)) CloudState.OtherServer else CloudState.SignedOut
            return try {
                client.request("list", null)?.let(::read) ?: CloudState.Missing
            } catch (refusal: Refusal) {
                CloudState.Refused(refusal.message.orEmpty())
            } catch (failure: Exception) {
                CloudState.Failed(failure.message.orEmpty())
            }
        }

        private fun JsonObject.text(key: String) = (this[key] as? JsonPrimitive)?.contentOrNull.orEmpty()
        private fun JsonObject.number(key: String) = (this[key] as? JsonPrimitive)?.let { it.longOrNull ?: it.contentOrNull?.toDoubleOrNull()?.toLong() } ?: 0L

        fun read(answer: JsonObject): CloudState.Ready {
            val backups = (answer["backups"] as? JsonArray).orEmpty().mapNotNull { it as? JsonObject }.map {
                CloudBackup(it.text("id"), it.text("name"), it.text("title_id"), it.number("size_bytes"), it.text("created_at"), it.text("state") == "ready")
            }.filter { ID.matches(it.id) }
            return CloudState.Ready((answer["write"] as? JsonPrimitive)?.booleanOrNull == true, backups.sumOf { it.size }, backups)
        }

        /** The storage of GarlicSaves only, and the file that was asked for. */
        fun storageUrl(address: String, id: String): URL {
            val url = runCatching { URI(address) }.getOrNull() ?: throw DtException("Invalid cloud storage address.")
            val host = url.host.orEmpty()
            if (url.scheme != "https" || url.port != -1 || url.userInfo != null || !host.startsWith("garlicsaves-backups") ||
                !host.endsWith(".linodeobjects.com") || url.path.orEmpty().substringAfterLast('/') != id
            ) throw DtException("Invalid cloud storage address.")
            return url.toURL()
        }

        private fun checked(id: String): String = id.takeIf(ID::matches) ?: throw DtException("Choose a backup first.")
    }

    private fun open(url: URL, method: String, seconds: Int): HttpURLConnection = (url.openConnection() as HttpURLConnection).apply {
        connectTimeout = 20_000
        readTimeout = seconds * 1000
        requestMethod = method
        instanceFollowRedirects = false
    }

    /** null: GarlicSaves does not know this page for this installation. */
    private fun request(action: String, body: JsonObject?): JsonObject? {
        val path = "/api/v1/cloud/$action"
        var url = URL(origin + path)
        repeat(2) { attempt ->
            val connection = open(url, if (body == null) "GET" else "POST", 45)
            try {
                connection.setRequestProperty("X-Worker-Key", key)
                connection.setRequestProperty("X-Installation-Id", installation)
                connection.setRequestProperty("Cache-Control", "no-store")
                connection.setRequestProperty("Accept", "application/json")
                if (body != null) {
                    connection.doOutput = true
                    connection.setRequestProperty("Content-Type", "application/json")
                    connection.outputStream.use { it.write(body.toString().toByteArray()) }
                }
                val status = connection.responseCode
                if (attempt == 0 && status in listOf(301, 302, 303, 307, 308)) {
                    // The key only follows GarlicSaves from one of its own addresses to the other.
                    val next = runCatching { URL(url, connection.getHeaderField("Location")) }.getOrNull()
                    if (next != null && "${next.protocol}://${next.authority}" in HOSTS && next.path.trimEnd('/') == path) {
                        url = next
                        return@repeat
                    }
                }
                if (status == 404 && body == null) return null
                val text = (if (status in 200..299) connection.inputStream else connection.errorStream)?.use { it.readBytes().decodeToString() }.orEmpty()
                val answer = runCatching { Json.parseToJsonElement(text) as? JsonObject }.getOrNull()
                if (status !in 200..299 || answer == null) {
                    val message = answer?.text("error")?.takeIf(String::isNotBlank) ?: "Cloud backup unavailable (HTTP $status)."
                    throw if (status == 401 || status == 403) Refusal(message) else DtException(message)
                }
                return answer
            } catch (failure: java.io.IOException) {
                throw DtException("Could not reach GarlicSaves.", failure)
            } finally {
                connection.disconnect()
            }
        }
        throw DtException("Could not reach GarlicSaves.")
    }

    private fun named(id: String) = buildJsonObject { put("id", checked(id)) }

    fun delete(id: String) {
        request("delete", named(id))
    }

    fun upload(file: File, name: String, title: String, cancelled: () -> Boolean, progress: (Int) -> Unit) {
        val size = file.length()
        if (size !in 1..CloudBundle.MAX) throw DtException("Choose a backup between 1 byte and 25 GB.")
        val plan = request("start", buildJsonObject { put("name", name); put("title_id", title); put("size", size) }) ?: throw DtException("Invalid upload plan.")
        val id = checked(plan.text("id"))
        try {
            val links = (plan["urls"] as? JsonArray).orEmpty().map { (it as? JsonPrimitive)?.contentOrNull.orEmpty() }
            if (plan.number("part_size") != PART || links.size.toLong() != (size + PART - 1) / PART) throw DtException("Invalid upload plan.")
            var sent = 0L
            file.inputStream().use { input ->
                for (link in links) {
                    val part = ByteArray(minOf(size - sent, PART).toInt())
                    var at = 0
                    while (at < part.size) at += input.read(part, at, part.size - at).also { if (it < 0) throw DtException("Incorrect backup length.") }
                    send(storageUrl(link, id), part, cancelled)
                    sent += part.size
                    progress((sent * 100 / size).toInt())
                }
            }
            if (cancelled()) throw DtException("Cancelled.")
            request("finish", named(id))
        } catch (failure: Exception) {
            runCatching { delete(id) }
            throw failure
        }
    }

    private fun send(url: URL, part: ByteArray, cancelled: () -> Boolean) {
        for (attempt in 1..3) {
            if (cancelled()) throw DtException("Cancelled.")
            val connection = open(url, "PUT", 300)
            val done = runCatching {
                connection.doOutput = true
                connection.setFixedLengthStreamingMode(part.size)
                connection.outputStream.use { it.write(part) }
                connection.responseCode in 200..299
            }.getOrDefault(false)
            connection.disconnect()
            if (done) return
            // A short cut of the connection gets time to come back.
            if (attempt < 3) Thread.sleep(attempt * 2000L)
        }
        throw DtException("Could not upload this backup. Check your connection and try again.")
    }

    fun download(backup: CloudBackup, output: OutputStream, cancelled: () -> Boolean, progress: (Int) -> Unit) {
        if (backup.size !in 1..CloudBundle.MAX) throw DtException("Invalid backup size.")
        val address = request("download", named(backup.id))?.text("url").orEmpty()
        val connection = open(storageUrl(address, backup.id), "GET", 60)
        try {
            if (connection.responseCode !in 200..299) throw DtException("Could not download the cloud backup.")
            connection.inputStream.use { copy(it, output, backup.size, cancelled, progress) }
        } catch (failure: java.io.IOException) {
            throw DtException("Could not download the cloud backup.", failure)
        } finally {
            connection.disconnect()
        }
    }

    private fun copy(input: InputStream, output: OutputStream, size: Long, cancelled: () -> Boolean, progress: (Int) -> Unit) {
        val block = ByteArray(256 * 1024)
        var received = 0L
        var shown = -1
        while (true) {
            if (cancelled()) throw DtException("Cancelled.")
            val count = input.read(block)
            if (count < 0) break
            received += count
            if (received > size) throw DtException("Unexpected cloud backup size.")
            output.write(block, 0, count)
            val percent = (received * 100 / size).toInt()
            if (percent != shown) progress(percent)
            shown = percent
        }
        if (received != size) throw DtException("Incomplete cloud backup.")
    }
}
