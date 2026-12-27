package com.garlictransfer.core.channel

import java.net.NetworkInterface
import org.junit.jupiter.api.Assertions.assertEquals
import org.junit.jupiter.api.Assertions.assertTrue
import org.junit.jupiter.api.Test

class ChannelHostTest {
    private fun response(address: String) = "HTTP/1.1 620 Server Standby\nhost-address:$address\n"
    private fun field(response: String, name: String): String? =
        response.lineSequence().firstOrNull { it.startsWith("$name:") }?.substringAfter(':')

    private val linkLocal = "fe80000000000000be3329fffedeb523"

    @Test
    fun `IPv4 when Prefer IPv6 is off or the PS5 sends an IPv4-mapped address`() {
        assertEquals("192.168.50.64", ChannelHost.choose("192.168.50.64", response(linkLocal), false, ::field).host)
        val mapped = "00000000000000000000ffffc0a85640"
        assertEquals("192.168.50.64", ChannelHost.choose("192.168.50.64", response(mapped), true, ::field).host)
        assertEquals("192.168.50.64", ChannelHost.choose("192.168.50.64", "HTTP/1.1 620\n", true, ::field).host)
    }

    @Test
    fun `a link-local address gets the interface that reaches the PS5, or the channel stays on IPv4`() {
        // The fe80:: address the PS5 sent (EINVAL when used without its interface).
        val none = ChannelHost.choose("192.168.50.64", response(linkLocal), true, ::field, interfaceFor = { null })
        assertEquals("192.168.50.64", none.host)
        assertTrue(none.note.startsWith("IPv4"))
        // An interface without a link-local address cannot scope it: IPv4.
        val any = NetworkInterface.getNetworkInterfaces().toList().first()
        val nic = NetworkInterface.getNetworkInterfaces().toList()
            .firstOrNull { candidate -> candidate.inetAddresses.toList().any { it is java.net.Inet6Address && it.isLinkLocalAddress } }
        if (nic == null) {
            assertEquals("192.168.50.64", ChannelHost.choose("192.168.50.64", response(linkLocal), true, ::field, interfaceFor = { any }).host)
        } else {
            val scoped = ChannelHost.choose("192.168.50.64", response(linkLocal), true, ::field, interfaceFor = { nic })
            assertTrue(scoped.host.startsWith("fe80:"), scoped.host)
            assertTrue(scoped.host.endsWith("%${nic.name}"), scoped.host)
        }
    }

    @Test
    fun `zeros instead of an address keep the channel on IPv4`() {
        for (empty in listOf("0".repeat(32), "0".repeat(31) + "1")) {
            assertEquals("192.168.50.64", ChannelHost.choose("192.168.50.64", response(empty), true, ::field).host)
        }
    }

    @Test
    fun `a global IPv6 address is used as it is`() {
        val global = "2a0102d8000000000000000000000005"
        assertEquals("2a01:2d8:0:0:0:0:0:5", ChannelHost.choose("192.168.50.64", response(global), true, ::field).host)
    }
}
