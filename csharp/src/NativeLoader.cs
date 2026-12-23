// Finds the C library: the environment variable, then the package, then the system search.
using System.Reflection;
using System.Runtime.InteropServices;

namespace RiceMath.Uncertain;

/// <summary>Finds the file of the C library.</summary>
public static class NativeLoader
{
    /// <summary>The name of the environment variable that names the file.</summary>
    public const string Variable = "RICEMATH_UNCERTAIN_LIB";

    private static readonly object Gate = new();
    private static bool installed;

    /// <summary>Gets the expected file name of the C library on this system.</summary>
    public static string ExpectedFileName =>
        OperatingSystem.IsWindows() ? "ricemath_uncertain_capi.dll"
        : OperatingSystem.IsMacOS() ? "libricemath_uncertain_capi.dylib"
        : "libricemath_uncertain_capi.so";

    /// <summary>Gives the text of the error when no library works.</summary>
    /// <returns>The message.</returns>
    public static string FailureMessage() =>
        $"The C library was not found. Set the environment variable {Variable} to the full path of the file {ExpectedFileName}, or put that file in the runtimes folder of the package.";

    internal static void Install()
    {
        lock (Gate)
        {
            if (installed)
            {
                return;
            }

            NativeLibrary.SetDllImportResolver(typeof(NativeLoader).Assembly, Resolve);
            installed = true;
        }
    }

    private static nint Resolve(string name, Assembly assembly, DllImportSearchPath? path)
    {
        if (name != Native.Lib)
        {
            return 0;
        }

        string? fromEnv = Environment.GetEnvironmentVariable(Variable);
        if (!string.IsNullOrEmpty(fromEnv))
        {
            if (NativeLibrary.TryLoad(fromEnv, out nint h))
            {
                return h;
            }

            throw new UncertainException(ErrorKind.LibraryNotLoaded, $"{Variable} names {fromEnv}, which cannot be loaded. {FailureMessage()}");
        }

        string packaged = Path.Combine(AppContext.BaseDirectory, "runtimes", RuntimeInformation.RuntimeIdentifier, "native", ExpectedFileName);
        if (File.Exists(packaged) && NativeLibrary.TryLoad(packaged, out nint p))
        {
            return p;
        }

        if (NativeLibrary.TryLoad(ExpectedFileName, assembly, path, out nint s))
        {
            return s;
        }

        throw new UncertainException(ErrorKind.LibraryNotLoaded, FailureMessage());
    }
}
