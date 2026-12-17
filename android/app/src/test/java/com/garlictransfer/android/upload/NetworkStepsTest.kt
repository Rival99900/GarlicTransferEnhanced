package com.garlictransfer.android.upload

import com.garlictransfer.android.R
import org.junit.Assert.assertEquals
import org.junit.Test

/** GarlicTransfer Enhanced 0.5.5 (A3): the network check in four steps on Android. */
class NetworkStepsTest {
    private val home = UploadReach.Local("192.168.1.30", 24)
    private fun inputs(
        local: UploadReach.Local? = home, ps5: String? = "192.168.1.20", answers: Boolean? = true,
        blocked: Boolean = false, preferIpv6: Boolean = false, linkLocal: Boolean = true, vpn: Boolean = false,
    ) = NetworkSteps.Inputs(local, ps5, answers, blocked, preferIpv6, linkLocal, vpn)

    @Test
    fun allGreenOnTheSameWifi() {
        val steps = NetworkSteps.evaluate(inputs())
        assertEquals(listOf(R.string.net_step_network, R.string.net_step_ports, R.string.net_step_ipv6, R.string.net_step_vpn), steps.map { it.title })
        assertEquals(List(4) { NetworkSteps.State.OK }, steps.map { it.state })
        assertEquals(R.string.net_network_ok, steps[0].text)
    }

    @Test
    fun aVirtualMachineBehindNatOrAnotherNetworkFails() {
        assertEquals(R.string.net_network_nat, NetworkSteps.evaluate(inputs(local = UploadReach.Local("10.0.2.15", 24)))[0].text)
        val other = NetworkSteps.evaluate(inputs(ps5 = "192.168.0.20"))[0]
        assertEquals(NetworkSteps.State.FAIL, other.state)
        assertEquals(listOf("192.168.1.30", "192.168.0.20"), other.args)
        assertEquals(NetworkSteps.State.FAIL, NetworkSteps.evaluate(inputs(local = null))[0].state)
    }

    @Test
    fun silentPs5RootPortsIpv6AndVpnAreOrange() {
        val steps = NetworkSteps.evaluate(inputs(answers = false, blocked = true, preferIpv6 = true, linkLocal = false, vpn = true))
        assertEquals(List(4) { NetworkSteps.State.WARN }, steps.map { it.state })
        assertEquals(NetworkSteps.Action.VPN_SETTINGS, steps[3].action)
        assertEquals(R.string.net_network_unknown, NetworkSteps.evaluate(inputs(ps5 = null))[0].text)
    }
}
