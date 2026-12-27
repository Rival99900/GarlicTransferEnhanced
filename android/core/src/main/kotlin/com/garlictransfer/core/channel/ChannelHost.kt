package com.garlictransfer.core.channel

import com.garlictransfer.core.util.hexToBytes
import java.net.DatagramSocket
import java.net.Inet4Address
import java.net.Inet6Address
import java.net.InetAddress
import java.net.NetworkInterface

/**
 * Host of the Data Transfer channels, like poc/dt_backend.py channel_host.
 *
 * With "Prefer IPv6 channels" on, the PS5's LAUNCH4 answer gives its IPv6
 * address (host-address). A link-local address (fe80::…) cannot be reached
 * without the interface it lives on: connecting to it bare fails with EINVAL
 * ("Invalid argument"). The interface is the one that reaches the PS5 over
 * IPv4; without one that has IPv6, the channel stays on IPv4.
 */
object ChannelHost {
    /** What was chosen, and why (one line for the session log's details). */
    data class Choice(val host: String, val note: String)

    fun choose(
        ipv4Host: String,
        response: String,
        preferIpv6: Boolean,
        field: (String, String) -> String?,
        interfaceFor: (String) -> NetworkInterface? = ::linkLocalInterface,
    ): Choice {
        if (':' in ipv4Host) return Choice(ipv4Host, "the PS5 was found over IPv6")
        if (!preferIpv6) return Choice(ipv4Host, "IPv4 (Prefer IPv6 channels is off)")
        val hex = field(response, "host-address")
        if (hex == null || hex.length != 32) return Choice(ipv4Host, "IPv4 (the PS5 sent no IPv6 address)")
        val address = runCatching { InetAddress.getByAddress(hex.hexToBytes()) }.getOrNull()
        // An IPv4-mapped address comes back as Inet4Address.
        if (address !is Inet6Address) return Choice(ipv4Host, "IPv4 (the PS5 sent an IPv4 address)")
        // Some consoles send zeros ("::") instead of an address: that one is this device.
        if (address.isAnyLocalAddress || address.isLoopbackAddress || address.isMulticastAddress) {
            return Choice(ipv4Host, "IPv4 (the PS5 sent an empty IPv6 address)")
        }
        if (!address.isLinkLocalAddress) return Choice(address.hostAddress, "IPv6 ${address.hostAddress}")
        val nic = runCatching { interfaceFor(ipv4Host) }.getOrNull()
            ?: return Choice(ipv4Host, "IPv4 (no network interface with IPv6 reaches the PS5)")
        val scoped = runCatching { Inet6Address.getByAddress(null, address.address, nic) }.getOrNull()
            ?: return Choice(ipv4Host, "IPv4 (${nic.name} has no link-local IPv6 address)")
        return Choice(scoped.hostAddress, "IPv6 link-local on ${nic.name}")
    }

    /**
     * The interface this device uses to reach [ipv4Host], when it is up and
     * has a link-local IPv6 address of its own. A UDP "connect" sends nothing:
     * it only asks the system which local address it would use.
     */
    fun linkLocalInterface(ipv4Host: String): NetworkInterface? {
        val local = DatagramSocket().use { probe ->
            probe.connect(InetAddress.getByName(ipv4Host), 1004)
            probe.localAddress
        }
        if (local !is Inet4Address || local.isAnyLocalAddress) return null
        val nic = NetworkInterface.getByInetAddress(local) ?: return null
        if (!nic.isUp) return null
        return nic.takeIf { candidate ->
            candidate.inetAddresses.toList().any { it is Inet6Address && it.isLinkLocalAddress }
        }
    }
}
