package com.garlictransfer.android.upload

import java.io.File
import java.net.Inet4Address
import java.net.NetworkInterface

/**
 * Experimental upload without root.
 *
 * The PS5 looks for a transfer source with a search on UDP 1006 and connects
 * to TCP 1004 (commands) and 1005 (data): ports under 1024, which Android
 * keeps for root. Without root this app listens on 41004-41006 instead,
 * says so in its search answer (host-request-port:41004), and sends that
 * answer every second, unasked, to the PS5 and to the network broadcast,
 * since it cannot hear the PS5's search. Whether the PS5 accepts that is
 * what this tries: the session log shows every packet and connection.
 */
object NoRootUpload {
    const val COMMAND_PORT = 41004
    const val DATA_PORT = 41005
    const val DISCOVERY_PORT = 41006
    private const val PS5_SEARCH_PORT = 1006

    /** The PS5's address from its last browse, then each network broadcast address. */
    fun targets(hostFile: File, broadcasts: List<String> = broadcastAddresses()): List<String> {
        val ps5 = runCatching { hostFile.readText().trim() }.getOrNull()
            ?.takeIf { Regex("""\d{1,3}(\.\d{1,3}){3}""").matches(it) }
        return (listOfNotNull(ps5) + broadcasts + "255.255.255.255").distinct().map { "$it:$PS5_SEARCH_PORT" }
    }

    fun broadcastAddresses(): List<String> = runCatching {
        NetworkInterface.getNetworkInterfaces().toList()
            .filter { it.isUp && !it.isLoopback }
            .flatMap { nic -> nic.interfaceAddresses.mapNotNull { (it.broadcast as? Inet4Address)?.hostAddress } }
    }.getOrDefault(emptyList())

    fun explain(log: (String) -> Unit) {
        log("[no-root] Experimental upload without root: ports 1004-1006 need root on Android, so this source listens on " +
            "$COMMAND_PORT-$DISCOVERY_PORT and announces itself to the PS5.")
        log("[no-root] On the PS5, open Data Transfer and look for GarlicTransfer. If it appears and the log shows " +
            "\"[cmd] connection from\", uploads without root work: please report it with this log.")
    }
}

/**
 * Whether the PS5 can open a connection to this device at all. An upload
 * needs it (the PS5 connects to the source), a download does not (the
 * device connects to the PS5). A virtual machine or emulator (Anderium,
 * BlueStacks, Android Studio…) usually sits behind NAT on 10.0.2.x: it can
 * reach the PS5, but the PS5 cannot reach it, with or without root.
 */
object UploadReach {
    data class Local(val address: String, val prefix: Int)

    /** A line for the session log when the PS5 cannot reach this device, else null. */
    fun problem(local: Local?, ps5: String?): String? {
        local ?: return null
        val nat = local.address.startsWith("10.0.2.") && local.prefix >= 24
        val otherNetwork = ps5 != null && !sameNetwork(local, ps5)
        if (!nat && !otherNetwork) return null
        val where = if (ps5 != null) " (the PS5 is at $ps5)" else ""
        return "[network] This device is at ${local.address}/${local.prefix}, not on the PS5's network$where. " +
            (if (nat) "That is the private network of a virtual machine or emulator (NAT): " else "") +
            "the PS5 cannot open a connection to it, so an upload cannot work here, with or without root. " +
            "Downloads still work, because this device connects to the PS5. Use a phone on the same Wi-Fi, or the PC app."
    }

    fun sameNetwork(local: Local, other: String): Boolean {
        val a = ipv4(local.address) ?: return true
        val b = ipv4(other) ?: return true
        val mask = if (local.prefix <= 0) 0 else (-1 shl (32 - local.prefix.coerceAtMost(32)))
        return (a and mask) == (b and mask)
    }

    private fun ipv4(text: String): Int? {
        val parts = text.trim().split('.').map { it.toIntOrNull() ?: return null }
        if (parts.size != 4 || parts.any { it !in 0..255 }) return null
        return parts.fold(0) { value, part -> (value shl 8) or part }
    }

    /** The IPv4 address (and prefix) this device uses toward [target] (default: the Wi-Fi network). */
    fun local(target: String?): Local? = runCatching {
        val address = java.net.DatagramSocket().use { probe ->
            probe.connect(java.net.InetAddress.getByName(target ?: "192.0.2.1"), 9)
            probe.localAddress
        } as? Inet4Address ?: return null
        val nic = NetworkInterface.getByInetAddress(address) ?: return Local(address.hostAddress, 24)
        val prefix = nic.interfaceAddresses.firstOrNull { it.address == address }?.networkPrefixLength?.toInt() ?: 24
        Local(address.hostAddress, prefix)
    }.getOrNull()
}
