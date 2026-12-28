package com.garlictransfer.android.ui

import com.garlictransfer.android.ui.components.stripShare
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class TransferStripTest {
    @Test
    fun `the share never leaves the bar`() {
        assertNull(stripShare(5, 0))
        assertEquals(0.5f, stripShare(50, 100))
        // The PS5 can send a little more than the size it gave.
        assertEquals(1f, stripShare(120, 100))
    }
}
