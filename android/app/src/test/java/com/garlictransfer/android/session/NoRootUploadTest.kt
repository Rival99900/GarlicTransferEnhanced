package com.garlictransfer.android.session

import com.garlictransfer.android.upload.NoRootUpload
import com.garlictransfer.android.upload.UploadReach
import java.io.File
import java.nio.file.Files
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class NoRootUploadTest {
    @Test
    fun targetsArePs5ThenBroadcastsOnTheSearchPort() {
        val dir = Files.createTempDirectory("noroot").toFile()
        val hostFile = File(dir, ConsoleSession.CONSOLE_HOST_FILE)
        assertEquals(listOf("192.168.50.255:1006", "255.255.255.255:1006"), NoRootUpload.targets(hostFile, listOf("192.168.50.255")))
        hostFile.writeText("192.168.50.64\n")
        assertEquals(
            listOf("192.168.50.64:1006", "192.168.50.255:1006", "255.255.255.255:1006"),
            NoRootUpload.targets(hostFile, listOf("192.168.50.255", "192.168.50.255")),
        )
        hostFile.writeText("not an address")
        assertEquals(listOf("255.255.255.255:1006"), NoRootUpload.targets(hostFile, emptyList()))
        dir.deleteRecursively()
    }

    @Test
    fun anEmulatorBehindNatCannotReceiveTheUpload() {
        val vm = UploadReach.problem(UploadReach.Local("10.0.2.15", 24), "192.168.50.64")!!
        assertTrue(vm, vm.contains("virtual machine or emulator"))
        assertTrue(vm, vm.contains("with or without root"))
        assertTrue(UploadReach.problem(UploadReach.Local("10.0.2.15", 24), null)!!.contains("NAT"))
        // Another subnet, not NAT: still unreachable.
        assertTrue(UploadReach.problem(UploadReach.Local("192.168.1.20", 24), "192.168.50.64")!!.contains("cannot open a connection"))
    }

    @Test
    fun aPhoneOnThePs5NetworkIsFine() {
        assertNull(UploadReach.problem(UploadReach.Local("192.168.50.30", 24), "192.168.50.64"))
        assertNull(UploadReach.problem(UploadReach.Local("10.0.2.40", 16), "10.0.7.9"))
        assertNull(UploadReach.problem(UploadReach.Local("192.168.50.30", 24), null))
        assertNull(UploadReach.problem(null, "192.168.50.64"))
    }
}
