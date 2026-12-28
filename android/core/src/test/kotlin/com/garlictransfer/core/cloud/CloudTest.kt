package com.garlictransfer.core.cloud

import com.garlictransfer.core.DtException
import com.garlictransfer.core.Titles
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.jsonObject
import org.junit.jupiter.api.Assertions.assertArrayEquals
import org.junit.jupiter.api.Assertions.assertEquals
import org.junit.jupiter.api.Assertions.assertFalse
import org.junit.jupiter.api.Assertions.assertNull
import org.junit.jupiter.api.Assertions.assertThrows
import org.junit.jupiter.api.Assertions.assertTrue
import org.junit.jupiter.api.Test
import org.junit.jupiter.api.io.TempDir
import java.io.File

class CloudTest {
    private val account = "0102030405060708"
    private val id = "0".repeat(32)

    @Test
    fun `a backup comes back with the same saves, for its account only`(@TempDir root: File) {
        val files = listOf("sdimg_first", "sdimg_second").map { name -> File(root, name).apply { writeText("the save $name") } }
        val bundle = File(root, "backup.gsbackup")
        CloudBundle.pack(account, "PPSA12345", files, bundle)
        assertFalse(bundle.readText().contains(account))
        val (owner, saves) = CloudBundle.unpack(listOf("0807060504030201", account), "PPSA12345", bundle, File(root, "out"))
        assertEquals(account, owner)
        assertEquals(files.map { it.name }, saves.map { it.name })
        for ((save, file) in saves.zip(files)) assertArrayEquals(file.readBytes(), save.readBytes())
        assertThrows(DtException::class.java) { CloudBundle.unpack(listOf("0807060504030201"), "PPSA12345", bundle, File(root, "other")) }
        assertThrows(DtException::class.java) { CloudBundle.unpack(listOf(account), "PPSA00000", bundle, File(root, "other")) }
        val bytes = bundle.readBytes()
        bytes[bytes.size - 40] = (bytes[bytes.size - 40] + 1).toByte()
        bundle.writeBytes(bytes)
        assertThrows(DtException::class.java) { CloudBundle.unpack(listOf(account), "PPSA12345", bundle, File(root, "damaged")) }
    }

    @Test
    fun `the header is the one of the desktop app`(@TempDir root: File) {
        val save = File(root, "sdimg_save").apply { writeText("x") }
        val bundle = File(root, "one.gsbackup")
        CloudBundle.pack(account, "PPSA12345", listOf(save), bundle)
        val bytes = bundle.readBytes()
        val size = java.nio.ByteBuffer.wrap(bytes, 4, 4).int
        assertEquals("GS1!", String(bytes, 0, 4))
        assertEquals(
            """{"title":"PPSA12345","owner":"${CloudBundle.owner(account)}","files":[{"name":"sdimg_save","size":1}]}""",
            String(bytes, 8, size),
        )
        assertEquals(8 + size + 1 + 32, bytes.size)
    }

    @Test
    fun `names and addresses that leave their place are refused`() {
        for (name in listOf("../escape", "a/b", ".hidden", "a\\b", "", "end.")) assertFalse(CloudBundle.safeName(name), name)
        assertTrue(CloudBundle.safeName("sdimg_SAVEDATA0"))
        CloudClient.storageUrl("https://garlicsaves-backups.us-iad-18.linodeobjects.com/pilot/$id?partNumber=1", id)
        for (address in listOf(
            "http://garlicsaves-backups.linodeobjects.com/pilot/$id", "https://garlicsaves-backups.linodeobjects.com.example.org/pilot/$id",
            "https://garlicsaves-backups.linodeobjects.com:8443/pilot/$id", "https://example.org/$id", "https://garlicsaves-backups.linodeobjects.com/pilot/other",
        )) assertThrows(DtException::class.java, { CloudClient.storageUrl(address, id) }, address)
        assertNull(CloudClient.of("https://example.org", "key", "installation"))
        assertEquals(CloudState.OtherServer, CloudClient.state("https://example.org", "key", "installation"))
        assertEquals(CloudState.SignedOut, CloudClient.state("https://garlicsaves.com", "", ""))
    }

    @Test
    fun `the answer of GarlicSaves is read`() {
        val answer = """{"write":true,"backups":[{"id":"$id","name":"Astro Bot - PPSA21567.gsbackup","title_id":"PPSA21567","size_bytes":2048,"state":"ready","created_at":"2026-12-28T10:00:00Z"},
            {"id":"${"1".repeat(32)}","name":"photo.zip","size_bytes":"1024","state":"uploading"},{"id":"nothing"}]}"""
        val state = CloudClient.read(Json.parseToJsonElement(answer).jsonObject)
        assertEquals(listOf(true, false), state.backups.map { it.restorable })
        assertEquals(3072L, state.used)
        assertTrue(state.member)
    }

    @Test
    fun `a backup carries the name of its game`() {
        val known = requireNotNull(Titles.name("PPSA01547"))
        assertEquals("$known - PPSA01547", Titles.label("PPSA01547"))
        assertTrue(CloudBundle.backupName("PPSA01547").endsWith(" - PPSA01547.gsbackup"))
        assertEquals("PPSA00000.gsbackup", CloudBundle.backupName("PPSA00000"))
    }
}
