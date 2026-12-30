package org.rhk.locker

import org.junit.Assert.*
import org.junit.Test

class PendingKeyTest {
    @Test fun everyCombinationAndDuplicateSubmit() {
        for (mask in 0..15) {
            val key = PendingKey("fixture", true)
            repeat(4) { if (mask and (1 shl it) != 0) key.toggle(it) }
            assertEquals(mask == 15, key.ready("create"))
            assertNull(key.take("rotate"))
            assertEquals(mask == 15, key.take("create") != null)
            assertNull(key.take("create"))
        }
    }
    @Test fun abandonedAnswersNeverFollowAReplacement() {
        val old = PendingKey("first", true)
        repeat(4) { old.toggle(it) }
        assertTrue(old.ready("create"))
        old.toggle(1)
        assertFalse(old.ready("create"))
        for (fresh in listOf(PendingKey("second",true), PendingKey("first",true))) {
            repeat(4) { assertFalse(fresh.checked(it)) }
            assertNull(fresh.take("create"))
        }
        val empty = PendingKey("",true)
        repeat(4) { empty.toggle(it) }
        assertNull(empty.take("create"))
    }
    @Test fun replacementRequiresTheNewSavedKey() {
        val key = PendingKey("replacement",false)
        assertNull(key.take("rotate"))
        key.toggle(1)
        assertNull(key.take("create"))
        assertNotNull(key.take("rotate"))
        assertNull(key.take("rotate"))
    }
}
