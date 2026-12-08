"""The loader failure of the ctypes layer, importable without loading the C library."""


class LibraryNotFoundError(OSError):
    """The configured or repository-local C library could not be loaded."""
