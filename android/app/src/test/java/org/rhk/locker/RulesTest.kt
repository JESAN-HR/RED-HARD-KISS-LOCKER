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
