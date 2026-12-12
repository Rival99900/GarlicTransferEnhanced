package com.garlictransfer.android.session

import com.garlictransfer.android.upload.NoRootUpload
import java.io.File
import java.nio.file.Files
import org.junit.Assert.assertEquals
import org.junit.Test

class NoRootUploadTest {
    @Test
    fun targetsArePs5ThenBroadcastsOnTheSearchPort() {
        val dir = Files.createTempDirectory("noroot").toFile()
        val hostFile = File(dir, ConsoleSession.CONSOLE_HOST_FILE)
        assertEquals(listOf("192.168.86.255:1006", "255.255.255.255:1006"), NoRootUpload.targets(hostFile, listOf("192.168.86.255")))
        hostFile.writeText("192.168.86.64\n")
        assertEquals(
            listOf("192.168.86.64:1006", "192.168.86.255:1006", "255.255.255.255:1006"),
            NoRootUpload.targets(hostFile, listOf("192.168.86.255", "192.168.86.255")),
        )
        hostFile.writeText("not an address")
        assertEquals(listOf("255.255.255.255:1006"), NoRootUpload.targets(hostFile, emptyList()))
        dir.deleteRecursively()
    }
}
