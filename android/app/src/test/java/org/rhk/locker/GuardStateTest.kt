package org.rhk.locker

import org.junit.Assert.*
import org.junit.Test

class GuardStateTest {
    private val state = GuardState()
    @Test fun wrongPinOrChangedSelectionCannotApprove() {
        val request = state.foreground("a", true, 0)!!
        assertFalse(state.approve(request, false, true))
        assertFalse(state.approve(request, true, false))
        assertSame(request, state.pending)
        assertTrue(state.approve(request, true, true))
        assertFalse(state.approve(request, true, true))
    }
    @Test fun visitEndsOnHomeOrScreenLock() {
        val request = state.foreground("a", true, 0)!!
        assertTrue(state.approve(request, true, true))
        assertNull(state.foreground("a", true, 1))
        state.foreground("home", false, 2)
        val again = state.foreground("a", true, 3)!!
        assertTrue(state.approve(again, true, true))
        state.reset()
        assertNotNull(state.foreground("a", true, 4))
    }
    @Test fun cancellationAndSwitchingInvalidateOldRequests() {
        val first = state.foreground("a", true, 0)!!
        assertNull(state.foreground("a", true, 1))
        val second = state.foreground("b", true, 2)!!
        state.cancel(first)
        assertFalse(state.approve(first, true, true))
        assertSame(second, state.pending)
        state.cancel(second)
        assertFalse(state.approve(second, true, true))
        assertNotNull(state.foreground("b", true, 3))
    }
    @Test fun authenticatedLaunchIsBoundedAndPackageSpecific() {
        state.launching("a", 0)
        assertNotNull(state.foreground("b", true, 1))
        assertNotNull(state.foreground("a", true, 2))
        state.launching("a", 10)
        assertNotNull(state.foreground("a", true, 5010))
        state.launching("a", 6000)
        assertNull(state.foreground("a", true, 6010))
        state.foreground("home",false,6020)
        assertNotNull(state.foreground("a",true,6030))
    }
    @Test fun transientWindowDoesNotInvalidateVisibleGate() {
        val first = state.foreground("a", true, 0)!!
        state.present(first)
        state.foreground("keyboard", false, 1)
        assertSame(first, state.pending)
        assertTrue(state.approve(first, true, true))
        state.foreground("home", false, 2)
        val next = state.foreground("a", true, 3)!!
        state.present(next)
        state.cancel(next)
        assertFalse(state.approve(next, true, true))
    }
    @Test fun settingsEmergencyAndRecoveryPathsAreExcluded() {
        fun allowed(pkg: String) = safeTarget(pkg,"self","launcher","dialer","keyboard")
        listOf("","self","launcher","dialer","keyboard","com.android.settings",
            "com.android.systemui","com.android.emergency","com.google.android.permissioncontroller",
            "com.android.documentsui").forEach { assertFalse(allowed(it)) }
        assertTrue(allowed("com.android.deskclock"))
        assertTrue(allowed("com.example.browser"))
    }
}
