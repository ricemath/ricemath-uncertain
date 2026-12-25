package com.ricemath.uncertain;

import java.io.IOException;
import java.io.InputStream;
import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.Linker;
import java.lang.foreign.MemoryLayout;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.SymbolLookup;
import java.lang.foreign.ValueLayout;
import java.lang.invoke.MethodHandle;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.attribute.PosixFilePermissions;
import java.util.Locale;
import java.util.Map;
import java.util.concurrent.ConcurrentHashMap;

/** Loads the C library and calls its functions. */
@SuppressWarnings("restricted") // the FFM API is the purpose of this class; the run enables native access
final class Native {
    /** The name of the system property that names the library file. */
    static final String PROPERTY = "ricemath.uncertain.lib";
    /** The name of the environment variable that names the library file. */
    static final String ENVIRONMENT = "RICEMATH_UNCERTAIN_LIB";
    /** The name of the library, without prefix and suffix. */
    static final String LIBRARY = "ricemath_uncertain_capi";

    private static final Linker LINKER = Linker.nativeLinker();
    private static SymbolLookup lookup;
    private static Path extractedDirectory;
    private static final Map<String, MethodHandle> HANDLES = new ConcurrentHashMap<>();

    private Native() {}

    private static synchronized SymbolLookup lookup() {
        if (lookup == null) {
            lookup = load();
        }
        return lookup;
    }

    private static SymbolLookup load() {
        String file = System.mapLibraryName(LIBRARY);
        StringBuilder tried = new StringBuilder();
        String named = System.getProperty(PROPERTY);
        if (named == null || named.isEmpty()) {
            named = System.getenv(ENVIRONMENT);
        }
        if (named != null && !named.isEmpty()) {
            try {
                return SymbolLookup.libraryLookup(Path.of(named), Arena.global());
            } catch (RuntimeException e) {
                tried.append(" Not loaded from ").append(named).append(": ").append(e.getMessage()).append('.');
            }
        }
        String platform = platform();
        String resource = "/native/" + platform + "/" + file;
        try (InputStream in = Native.class.getResourceAsStream(resource)) {
            if (in != null) {
                Path directory = Files.getFileStore(Path.of(System.getProperty("java.io.tmpdir")))
                        .supportsFileAttributeView("posix")
                        ? Files.createTempDirectory("ricemath-uncertain-",
                                PosixFilePermissions.asFileAttribute(PosixFilePermissions.fromString("rwx------")))
                        : Files.createTempDirectory("ricemath-uncertain-");
                Path copy = directory.resolve(file);
                Arena arena = Arena.ofShared();
                Runtime.getRuntime().addShutdownHook(new Thread(() -> {
                    arena.close();
                    try {
                        Files.deleteIfExists(copy);
                        Files.deleteIfExists(directory);
                    } catch (IOException ignored) {
                        // A process terminating abruptly may leave its private temporary directory.
                    }
                }, "ricemath-uncertain-cleanup"));
                Files.copy(in, copy);
                SymbolLookup loaded = SymbolLookup.libraryLookup(copy, arena);
                extractedDirectory = directory;
                return loaded;
            }
        } catch (IOException | RuntimeException e) {
            tried.append(" The library in the jar did not load: ").append(e.getMessage()).append('.');
        }
        try {
            return SymbolLookup.libraryLookup(file, Arena.global());
        } catch (RuntimeException e) {
            tried.append(" Not found on the system library path: ").append(e.getMessage()).append('.');
        }
        throw new UncertainException(
                ErrorKind.LIBRARY_NOT_LOADED,
                "load",
                "The library " + file + " for platform " + platform + " was not found at " + resource
                        + ". Set the system property " + PROPERTY
                        + " or the environment variable " + ENVIRONMENT + " to the file " + file + "." + tried,
                null);
    }

    /** Canonical jar platform name, including unknown names for useful error messages. */
    static String platform() {
        String os = System.getProperty("os.name", "").toLowerCase(Locale.ROOT).replace(' ', '-');
        if (os.startsWith("windows")) {
            os = "windows";
        } else if (os.equals("mac-os-x") || os.equals("darwin") || os.equals("macos")) {
            os = "macos";
        }
        String arch = System.getProperty("os.arch", "").toLowerCase(Locale.ROOT);
        arch = switch (arch) {
            case "amd64", "x86_64" -> "x86_64";
            case "arm64", "aarch64" -> "aarch64";
            default -> arch;
        };
        return os + "-" + arch;
    }

    /** The private directory used by the bundled loader, or null for an external library. */
    static Path extractedDirectory() {
        return extractedDirectory;
    }

    private static MemoryLayout layoutOf(Object arg) {
        if (arg instanceof Double) {
            return ValueLayout.JAVA_DOUBLE;
        }
        if (arg instanceof Float) {
            return ValueLayout.JAVA_FLOAT;
        }
        if (arg instanceof Integer) {
            return ValueLayout.JAVA_INT;
        }
        if (arg instanceof Long) {
            return ValueLayout.JAVA_LONG;
        }
        return ValueLayout.ADDRESS;
    }

    private static MethodHandle handle(String function, FunctionDescriptor descriptor) {
        return HANDLES.computeIfAbsent(function, name -> {
            MemorySegment symbol = lookup().find(name).orElseThrow(() -> new UncertainException(
                    ErrorKind.LIBRARY_NOT_LOADED, name, "The library has no function " + name + ".", null));
            return LINKER.downcallHandle(symbol, descriptor);
        });
    }

    private static RuntimeException unchecked(String function, Throwable t) {
        if (t instanceof RuntimeException r) {
            return r;
        }
        if (t instanceof Error e) {
            throw e;
        }
        return new UncertainException(ErrorKind.PANIC, function, "The call failed: " + t, t);
    }

    /**
     * Calls a C function that returns a status, and throws when the status is not 0.
     *
     * @param function the C function name without the prefix {@code rm_uncertain_}
     * @param args the arguments: Double, Integer, Long or MemorySegment
     */
    static void call(String function, Object... args) {
        int status = callStatus(function, args);
        if (status != 0) {
            throw new UncertainException(ErrorKind.fromStatus(status), "rm_uncertain_" + function, statusName(status));
        }
    }

    /**
     * Calls a C function that returns a status, and gives the status back.
     *
     * @param function the C function name without the prefix {@code rm_uncertain_}
     * @param args the arguments: Double, Float, Integer, Long or MemorySegment
     * @return the status; 0 is success
     */
    static int callStatus(String function, Object... args) {
        String name = "rm_uncertain_" + function;
        MemoryLayout[] layouts = new MemoryLayout[args.length];
        for (int i = 0; i < args.length; i++) {
            layouts[i] = layoutOf(args[i]);
        }
        try {
            return (int) handle(name, FunctionDescriptor.of(ValueLayout.JAVA_INT, layouts)).invokeWithArguments(args);
        } catch (Throwable t) {
            throw unchecked(name, t);
        }
    }

    /**
     * Calls a C function that returns nothing.
     *
     * @param function the C function name without the prefix {@code rm_uncertain_}
     * @param args the arguments
     */
    static void callVoid(String function, Object... args) {
        String name = "rm_uncertain_" + function;
        MemoryLayout[] layouts = new MemoryLayout[args.length];
        for (int i = 0; i < args.length; i++) {
            layouts[i] = layoutOf(args[i]);
        }
        try {
            handle(name, FunctionDescriptor.ofVoid(layouts)).invokeWithArguments(args);
        } catch (Throwable t) {
            throw unchecked(name, t);
        }
    }

    /**
     * Calls a C function that returns a static string.
     *
     * @param function the C function name without the prefix {@code rm_uncertain_}
     * @param args the arguments
     * @return the text
     */
    static String callString(String function, Object... args) {
        String name = "rm_uncertain_" + function;
        MemoryLayout[] layouts = new MemoryLayout[args.length];
        for (int i = 0; i < args.length; i++) {
            layouts[i] = layoutOf(args[i]);
        }
        try {
            MemorySegment text = (MemorySegment) handle(name, FunctionDescriptor.of(ValueLayout.ADDRESS, layouts))
                    .invokeWithArguments(args);
            return text.reinterpret(Long.MAX_VALUE).getString(0);
        } catch (Throwable t) {
            throw unchecked(name, t);
        }
    }

    private static String statusName(int status) {
        return callString("status_name", status);
    }

    /**
     * Returns the linker.
     *
     * @return the native linker
     */
    static Linker linker() {
        return LINKER;
    }
}
