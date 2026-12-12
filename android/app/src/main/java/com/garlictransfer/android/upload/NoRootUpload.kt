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
