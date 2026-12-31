package org.rhk.locker

import java.io.*
import java.nio.file.Files
import java.util.concurrent.*
import org.junit.Assert.*
import org.junit.Test

class OperationsTest {
    @Test fun launcherAndVaultCredentialsStaySeparate() {
        assertTrue(validLauncherPin("1234","1234"))
        assertFalse(validPass("1234","1234"))
        for (bad in listOf(" 123 ", "🔒🔒🔒","é".repeat(513))) assertFalse(validLauncherPin(bad,bad))
        assertFalse(validLauncherPin("1234","4321"))
        assertEquals("authorize",operation("unlock",true))
        fails { Request<String>("","unlock",rule=RuleRequest("test",Rule.ADD)) }
    }

    @Test fun shortcutsKeepDistinctPackageIdentities() {
        val apps=mapOf("b" to "Browser","a" to "Browser","org.mail" to "Email")
        assertEquals(listOf("a","b"),matchingApps(apps,apps.keys,"  BROW "))
        assertEquals(listOf("org.mail"),matchingApps(apps,apps.keys,"ORG."))
        assertEquals(listOf("b","gone"),matchingApps(apps,setOf("b","gone"),""))
    }

    private fun fixture(block: (File) -> Unit) {
        val root = Files.createTempDirectory("locker-lab").toFile()
        try { block(root) } finally { root.deleteRecursively() }
    }
    private fun fails(block: () -> Unit) {
        assertTrue(runCatching(block).isFailure)
    }

    @Test fun lockBeforePublicationAndNoLateUi() = fixture { dir ->
        val owner = Owner()
        val ticket = owner.begin()
        val ready = CountDownLatch(1)
        val resume = CountDownLatch(1)
        val marker = File(dir, "external")
        val secret = byteArrayOf(1,2)
        val other = byteArrayOf(3)
        val task = FutureTask {
            staged(dir,ticket,secret,other) { stage ->
                val file = File(stage,"outgoing").apply { writeText("disposable") }
                ready.countDown()
                check(resume.await(10,TimeUnit.SECONDS))
                publish(ticket,file,{marker.outputStream()},{marker.inputStream()})
            }
        }
        Thread(task).start()
        assertTrue(ready.await(10,TimeUnit.SECONDS))
        owner.invalidate()
        resume.countDown()
        fails { task.get(10,TimeUnit.SECONDS) }
        assertFalse(owner.finish(ticket))
        assertFalse(marker.exists())
        assertTrue(dir.list().orEmpty().isEmpty())
        assertTrue((secret+other).all { it.toInt() == 0 })
    }

    @Test fun slowProviderStopsAfterInFlightChunk() = fixture { dir ->
        val ticket = Ticket()
        val file = File(dir,"sample").apply { writeBytes(ByteArray(180000) { 7 }) }
        val started = CountDownLatch(1)
        val resume = CountDownLatch(1)
        val sink = object: ByteArrayOutputStream() {
            override fun write(bytes:ByteArray, off:Int, len:Int) {
                started.countDown()
                check(resume.await(10, TimeUnit.SECONDS))
                super.write(bytes, off, len)
            }
        }
        val warning=File(dir,"unverified-output")
        val task = FutureTask { publishNew(ticket,warning,file,{sink},{error("no verification after cancellation")}) }
        Thread(task).start()
        assertTrue(started.await(10,TimeUnit.SECONDS))
        ticket.cancel()
        resume.countDown()
        fails { task.get(10,TimeUnit.SECONDS) }
        assertEquals(65536,sink.size())
        assertTrue(warning.exists())
        fails { publishNew(Ticket(),warning,file,{sink},{error("must review first")}) }
        assertEquals(65536,sink.size())
        assertTrue(warning.delete())
        val retry=ByteArrayOutputStream()
        publishNew(Ticket(),warning,file,{retry},{retry.toByteArray().inputStream()})
        assertArrayEquals(file.readBytes(),retry.toByteArray())
        assertFalse(warning.exists())
    }

    @Test fun failureCleanupAndRetry() = fixture { dir ->
        val data=ByteArray(150001){ it.toByte() }
        val file=File(dir,"sample").apply { writeBytes(data) }
        for (kind in listOf("provider rejected","no space")) {
            val ticket=Ticket()
            val secret = byteArrayOf(5)
            fails {
                staged(dir,ticket,secret,byteArrayOf()) { stage ->
                    File(stage,"incoming").writeBytes(data)
                    publish(ticket,file,{object:OutputStream(){
                        override fun write(value:Int) { throw IOException(kind) }
                    }},{file.inputStream()})
                }
            }
            assertEquals(0,secret.single().toInt())
            assertEquals(listOf("sample"),dir.list().orEmpty().toList())
        }
        fails { publish(Ticket(),file,{ByteArrayOutputStream()},{byteArrayOf(1).inputStream()}) }
        val copy=ByteArrayOutputStream()
        publish(Ticket(),file,{copy},{copy.toByteArray().inputStream()})
        assertArrayEquals(data,copy.toByteArray())
    }

    @Test fun recreationAndUniqueStaging() = fixture { dir ->
        val first=Owner()
        val old=first.begin()
        first.invalidate()
        val fresh=Owner()
        val next=fresh.begin()
        assertFalse(fresh.finish(old))
        staged(dir,next,byteArrayOf(),byteArrayOf()) { outside ->
            val marker = File(outside,"outgoing").apply { writeText("first") }
            staged(dir,Ticket(),byteArrayOf(),byteArrayOf()) { inside -> assertNotEquals(outside,inside) }
            assertTrue(marker.exists())
        }
        assertTrue(fresh.finish(next))
        val abandoned=File(dir,".work-"+java.util.UUID.randomUUID()).apply { mkdir() }
        File(abandoned,"outgoing").writeText("discard")
        LocalWork.sweep(dir)
        assertFalse(abandoned.exists())
    }

    @Test fun pickerRequiresExactRequestAndVault() {
        val old=Pick("v","export",2)
        assertNull(old.resolve(null,"v","uri"))
        assertNull(old.resolve(old,"v",null))
        assertNull(old.resolve(Pick("v","export",2),"v","uri"))
        assertNull(old.resolve(old,"other","uri"))
        val selection=old.resolve(old,"v","uri")
        assertEquals(2,Request("v","export",selection).selection?.index)
        fails { Request("v","backup",selection) }
        fails { Request("wrong","export",selection) }
    }

    @Test fun durableCredentialOutcomeAfterCancellation() = fixture { dir ->
        val vault=File(dir,"vault.rhk").apply { writeBytes(ByteArray(215)) }
        val store=VaultCommit(dir)
        for ((index,cmd) in listOf("password","rotate").withIndex()) {
            val bytes=ByteArray(215){(index+1).toByte()}
            val original=vault.readBytes()
            staged(dir,Ticket(),byteArrayOf(),byteArrayOf()) { stage ->
                File(stage,"vault.rhk").writeBytes(bytes)
                val ticket=Ticket().also { it.cancel() }
                fails { store.commit(ticket,stage,cmd) }
                assertArrayEquals(original,vault.readBytes())
                val active=Ticket()
                store.commit(active,stage,cmd)
                active.cancel()
            }
            assertArrayEquals(bytes,vault.readBytes())
            assertTrue(VaultCommit(dir).result()!!.endsWith("committed."))
            store.acknowledge()
            assertNull(store.result())
        }
        File(dir,"credential-result").writeText("rotate incomplete")
        assertTrue(store.result()!!.contains("interrupted"))
    }

    @Test fun timeoutAndRetryUseMonotonicDeadlines() {
        var clock=3L
        val owner=Owner { clock }
        val ticket=owner.begin()
        clock += 119999
        assertTrue(ticket.live)
        owner.touch()
        clock += 120000
        assertFalse(owner.finish(ticket))
        var writes=0
        fails { ticket.providerCall { writes++ } }
        fails { applyRule(ticket,RuleRequest("example",Rule.ADD),true,emptySet(),{writes++}){} }
        assertEquals(0,writes)
        val gate=RetryGate()
        gate.failed(clock)
        assertFalse(gate.ready(clock+1499))
        assertTrue(gate.ready(clock+1500))
    }

    @Test fun interruptedReceiptRetainsOriginal() = fixture { dir ->
        val old=ByteArray(215)
        val live=File(dir,"vault.rhk").apply { writeBytes(old) }
        val ticket=Ticket()
        val store=VaultCommit(dir) { ticket.cancel() }
        staged(dir,ticket,byteArrayOf(),byteArrayOf()) { stage ->
            File(stage,"vault.rhk").writeBytes(ByteArray(215){1})
            fails { store.commit(ticket,stage,"password") }
        }
        assertArrayEquals(old,live.readBytes())
        assertTrue(VaultCommit(dir).result()!!.contains("interrupted"))
    }

    @Test fun authenticatedRulesAndStaleResults() = fixture { dir ->
        val prefs=File(dir,"apps")
        fun load()=if (prefs.exists()) prefs.readLines().toSet() else emptySet()
        val save:(Set<String>)->Unit={ prefs.writeText(it.joinToString("\n")) }
        val add=RuleRequest("org.example.one",Rule.ADD)
        val remove=add.copy(action=Rule.REMOVE)
        for (request in listOf(add,remove)) {
            val original=load()
            fails { applyRule(Ticket(),request,false,original,save){} }
            assertEquals(original,load())
            val owner=Owner()
            val ticket=owner.begin()
            fails { owner.begin() }
            owner.invalidate()
            assertFalse(owner.finish(ticket))
            fails { applyRule(ticket,request,true,original,save){} }
            assertEquals(original,load())
            applyRule(Ticket(),request,true,original,save){}
            assertEquals(request==add,load().contains(add.pkg))
        }
        fails { applyRule(Ticket(),add.copy(action=Rule.LAUNCH),true,load(),save){} }
    }
}
