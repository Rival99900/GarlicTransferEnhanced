package com.garlictransfer.android.upload

import android.content.Context
import android.net.ConnectivityManager
import android.net.NetworkCapabilities
import com.garlictransfer.android.R
import com.garlictransfer.android.root.Ports
import com.garlictransfer.android.settings.AppSettings
import java.net.Inet6Address
import java.net.InetAddress
import java.net.NetworkInterface

/**
 * GarlicTransfer Enhanced 0.5.5 (A3): the network check of the PC app, in four
 * steps on Android (a phone has no firewall to open): same network as the
 * PS5, ports, link-local IPv6, VPN. Each step is green, orange or red.
 */
object NetworkSteps {
    enum class State { OK, WARN, FAIL }
    enum class Action { NONE, VPN_SETTINGS }

    data class Step(val title: Int, val state: State, val text: Int, val args: List<String> = emptyList(), val action: Action = Action.NONE)

    /** What the checks read, so [evaluate] can be tested without a phone. */
    data class Inputs(
        val local: UploadReach.Local?,
        val ps5: String?,
        val ps5Answers: Boolean?,
        val lowPortsBlocked: Boolean,
        val preferIpv6: Boolean,
        val linkLocalIpv6: Boolean,
        val vpn: Boolean,
    )

    fun evaluate(input: Inputs): List<Step> {
        val local = input.local
        val nat = local != null && local.address.startsWith("10.0.2.") && local.prefix >= 24
        val network = when {
            local == null -> Step(R.string.net_step_network, State.FAIL, R.string.net_network_none)
            nat -> Step(R.string.net_step_network, State.FAIL, R.string.net_network_nat, listOf(local.address))
            input.ps5 == null -> Step(R.string.net_step_network, State.OK, R.string.net_network_unknown, listOf(local.address))
            !UploadReach.sameNetwork(local, input.ps5) ->
                Step(R.string.net_step_network, State.FAIL, R.string.net_network_other, listOf(local.address, input.ps5))
            input.ps5Answers == false -> Step(R.string.net_step_network, State.WARN, R.string.net_network_silent, listOf(input.ps5))
            else -> Step(R.string.net_step_network, State.OK, R.string.net_network_ok, listOf(local.address))
        }
        val ports = if (input.lowPortsBlocked) Step(R.string.net_step_ports, State.WARN, R.string.net_ports_root)
        else Step(R.string.net_step_ports, State.OK, R.string.net_ports_ok)
        val ipv6 = if (input.preferIpv6 && !input.linkLocalIpv6) Step(R.string.net_step_ipv6, State.WARN, R.string.net_ipv6_off)
        else Step(R.string.net_step_ipv6, State.OK, R.string.net_ipv6_ok)
        val vpn = if (input.vpn) Step(R.string.net_step_vpn, State.WARN, R.string.net_vpn_on, action = Action.VPN_SETTINGS)
        else Step(R.string.net_step_vpn, State.OK, R.string.net_vpn_ok)
        return listOf(network, ports, ipv6, vpn)
    }

    /** Reads the phone's network (call off the main thread: it pings the PS5). */
    fun run(context: Context, ps5: String?): List<Step> {
        val target = ps5?.trim()?.takeIf { it.matches(Regex("""\d{1,3}(\.\d{1,3}){3}""")) }
        val answers = target?.let { runCatching { InetAddress.getByName(it).isReachable(1500) }.getOrNull() }
        val manager = context.getSystemService(ConnectivityManager::class.java)
        val vpn = runCatching {
            manager?.getNetworkCapabilities(manager.activeNetwork)?.hasTransport(NetworkCapabilities.TRANSPORT_VPN) == true
        }.getOrDefault(false)
        val linkLocal = runCatching {
            NetworkInterface.getNetworkInterfaces().toList().filter { it.isUp && !it.isLoopback }
                .flatMap { it.inetAddresses.toList() }.any { it is Inet6Address && it.isLinkLocalAddress }
        }.getOrDefault(false)
        return evaluate(
            Inputs(
                local = UploadReach.local(target),
                ps5 = target,
                ps5Answers = answers,
                lowPortsBlocked = runCatching { Ports.lowPortsBlocked() }.getOrDefault(true),
                preferIpv6 = AppSettings.load(context).preferIpv6,
                linkLocalIpv6 = linkLocal,
                vpn = vpn,
            ),
        )
    }
}
