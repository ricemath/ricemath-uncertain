package com.ricemath.uncertain;

import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.attribute.PosixFilePermissions;
import java.util.List;
import java.util.concurrent.TimeUnit;

/** Tests bundled loading, platform aliases, errors, privacy, and shutdown cleanup. */
public final class LoaderTest {
    private LoaderTest() {}

    private static void require(boolean ok, String message) {
        if (!ok) {
            throw new AssertionError(message);
        }
    }

    private static void aliases() {
        String os = System.getProperty("os.name");
        String arch = System.getProperty("os.arch");
        try {
            for (String[] item : List.of(
                    new String[] {"Linux", "amd64", "linux-x86_64"},
                    new String[] {"Linux", "aarch64", "linux-aarch64"},
                    new String[] {"Mac OS X", "x86_64", "macos-x86_64"},
                    new String[] {"Darwin", "arm64", "macos-aarch64"},
                    new String[] {"Windows 11", "amd64", "windows-x86_64"},
                    new String[] {"Windows Server 2025", "aarch64", "windows-aarch64"})) {
                System.setProperty("os.name", item[0]);
                System.setProperty("os.arch", item[1]);
                require(Native.platform().equals(item[2]), "platform alias " + item[2]);
            }
        } finally {
            System.setProperty("os.name", os);
            System.setProperty("os.arch", arch);
        }
    }

    /**
     * Runs parent checks or a child process probe.
     * @param args optional probe mode
     * @throws Exception if a check fails
     */
    public static void main(String[] args) throws Exception {
        if (args.length > 0 && args[0].equals("platform")) {
            System.out.println(Native.platform());
            return;
        }
        aliases();
        if (args.length > 0) {
            if (args[0].equals("unknown")) {
                System.setProperty("os.arch", "unsupported-test-cpu");
                try {
                    Uncertain.version();
                    throw new AssertionError("unsupported platform loaded");
                } catch (UncertainException e) {
                    require(e.kind() == ErrorKind.LIBRARY_NOT_LOADED, "wrong error kind");
                    require(e.getMessage().contains("unsupported-test-cpu"), "missing platform");
                    require(e.getMessage().contains(Native.PROPERTY), "missing override property");
                    System.out.println("unsupported platform ok");
                }
            } else {
                require(!Uncertain.version().isEmpty(), "version");
                Path directory = Native.extractedDirectory();
                require(directory != null && Files.isDirectory(directory), "did not load bundled library");
                if (Files.getFileStore(directory).supportsFileAttributeView("posix")) {
                    require(Files.getPosixFilePermissions(directory).equals(
                            PosixFilePermissions.fromString("rwx------")), "temporary directory is not private");
                }
                System.out.println(directory);
            }
            return;
        }
        String java = Path.of(System.getProperty("java.home"), "bin", "java").toString();
        for (String mode : List.of("bundled", "unknown")) {
            ProcessBuilder builder = new ProcessBuilder(java, "--enable-native-access=ALL-UNNAMED",
                    "-Djava.library.path=", "-cp", System.getProperty("java.class.path"),
                    LoaderTest.class.getName(), mode);
            for (String name : List.of(Native.ENVIRONMENT, "LD_LIBRARY_PATH", "DYLD_LIBRARY_PATH",
                    "JAVA_TOOL_OPTIONS", "JDK_JAVA_OPTIONS", "_JAVA_OPTIONS")) {
                builder.environment().remove(name);
            }
            Process child = builder.start();
            require(child.waitFor(15, TimeUnit.SECONDS), "loader probe timed out");
            String output = new String(child.getInputStream().readAllBytes()).strip();
            String error = new String(child.getErrorStream().readAllBytes());
            require(child.exitValue() == 0, "loader probe: " + output + error);
            if (mode.equals("bundled")) {
                require(!Files.exists(Path.of(output)), "shutdown did not remove " + output);
            }
        }
        System.out.println("LoaderTest ok: aliases, bundled load, private directory, cleanup, unsupported platform");
    }
}
