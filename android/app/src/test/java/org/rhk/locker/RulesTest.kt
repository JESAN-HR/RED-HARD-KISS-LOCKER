package org.rhk.locker

import org.junit.Assert.*
import org.junit.Test

class RulesTest {
    @Test fun separateCredentials() {
        assertEquals("authorize", operation("authorize",true))
        assertEquals("recover/password", operation("password",true))
        assertEquals("list", operation("list",false))
    }
    @Test fun passwordConfirmation() {
        assertFalse(validPass("short","short"))
        assertFalse(validPass("synthetic password","different"))
        assertTrue(validPass("synthetic password","synthetic password"))
        assertFalse(validPass("x".repeat(1025),"x".repeat(1025)))
    }
}

class GlassTest {
    @Test fun opacityBoundsAndOverrides() {
        assertEquals(0.85f, Glass().alpha(false), 0f)
        for (n in 0..120) {
            assertEquals(n.coerceIn(20,100) / 100f, Glass(true,n).alpha(false), 0f)
            assertEquals(1f, Glass(true,n).alpha(true), 0f)
            assertEquals(1f, Glass(false,n).alpha(false), 0f)
        }
    }
}
