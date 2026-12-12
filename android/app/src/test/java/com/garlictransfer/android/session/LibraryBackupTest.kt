package com.garlictransfer.android.session

import java.io.ByteArrayInputStream
import java.io.ByteArrayOutputStream
import java.io.File
import java.nio.file.Files
import java.util.zip.ZipEntry
import java.util.zip.ZipOutputStream
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertThrows
import org.junit.Assert.assertTrue
import org.junit.Test

class LibraryBackupTest {
    private fun dir(): File = Files.createTempDirectory("gte-backup").toFile()

    @Test
    fun `a backup restores the saves and pairings without overwriting`() {
        val source = dir()
        File(source, "profiles/ABC/Saves/PPSA01234/sdimg_DATA").apply { parentFile.mkdirs(); writeText("save") }
        File(source, "profiles/ABC/metadata.db").writeText("db")
        File(source, "pairings/ABC-1.00/pairing-prefix.bin").apply { parentFile.mkdirs(); writeText("pair") }
        File(source, "cache-not-saved.txt").writeText("x")
        val zip = ByteArrayOutputStream()
        assertEquals(3, LibraryBackup.export(source, zip))

        val target = dir()
        File(target, "profiles/ABC/metadata.db").apply { parentFile.mkdirs(); writeText("newer") }
        val result = LibraryBackup.restore(target, ByteArrayInputStream(zip.toByteArray()))
        assertEquals(LibraryBackup.Result(files = 2, skipped = 1), result)
        assertEquals("save", File(target, "profiles/ABC/Saves/PPSA01234/sdimg_DATA").readText())
        assertEquals("newer", File(target, "profiles/ABC/metadata.db").readText())
        assertEquals("pair", File(target, "pairings/ABC-1.00/pairing-prefix.bin").readText())
        assertFalse(File(target, "cache-not-saved.txt").exists())
    }

    @Test
    fun `a ZIP from elsewhere or with escaping paths is refused`() {
        val plain = ByteArrayOutputStream().also { out ->
            ZipOutputStream(out).use { it.putNextEntry(ZipEntry("profiles/x")); it.write(1); it.closeEntry() }
        }
        assertThrows(IllegalArgumentException::class.java) {
            LibraryBackup.restore(dir(), ByteArrayInputStream(plain.toByteArray()))
        }
        val evil = ByteArrayOutputStream().also { out ->
            ZipOutputStream(out).use { zip ->
                zip.putNextEntry(ZipEntry("garlictransfer-enhanced-android-backup.txt")); zip.closeEntry()
                zip.putNextEntry(ZipEntry("profiles/../../evil")); zip.write(1); zip.closeEntry()
                zip.putNextEntry(ZipEntry("other/file")); zip.write(1); zip.closeEntry()
            }
        }
        val target = dir()
        assertEquals(LibraryBackup.Result(0, 2), LibraryBackup.restore(target, ByteArrayInputStream(evil.toByteArray())))
        assertTrue(target.listFiles().orEmpty().isEmpty())
    }
}
