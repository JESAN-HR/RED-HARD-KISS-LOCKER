package org.rhk.locker;
import java.nio.file.*;
import java.util.Arrays;

/** Exercise the exact JNI entry point against a vault created by the CLI on Linux. */
public final class Native {
    private native String call(String root, String op, String arg, byte[] credential, byte[] other);
    public static void main(String[] args) throws Exception {
        System.loadLibrary("locker_android");
        Native bridge = new Native();
        byte[] key = System.in.readNBytes(64);
        try {
            String listing = bridge.call(args[0], "recover/list", "", key, new byte[0]);
            if (!"[\"sample\"]".equals(listing)) throw new AssertionError("listing");
            if (!"OK".equals(bridge.call(args[0],"recover/export","0",key,new byte[0])))
                throw new AssertionError("export");
            if (Files.mismatch(Path.of(args[0],"sample"),Path.of(args[0],"outgoing")) != -1)
                throw new AssertionError("content");
            System.out.println("PASS Linux JVM JNI consumed CLI vault and exported an identical file");
        } finally { Arrays.fill(key,(byte)0); }
    }
}
