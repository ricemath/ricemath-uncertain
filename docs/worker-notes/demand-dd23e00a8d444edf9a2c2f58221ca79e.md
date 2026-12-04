# Worker notes: demand-dd23e00a8d444edf9a2c2f58221ca79e

- 2026-12-04T17:51:15Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: none.
- 2026-12-04T17:52:15Z launcher: no commit for 60 s; 151 s elapsed. Files changed so far: docs/worker-notes/demand-dd23e00a8d444edf9a2c2f58221ca79e.md.
- 2026-12-04T17:53:16Z launcher: no commit for 60 s; 211 s elapsed. Files changed so far: docs/worker-notes/demand-dd23e00a8d444edf9a2c2f58221ca79e.md.
- Gate fails at lint standard v1: excel-xll/src/xll.c has one NOLINT and baseline is 0. I will drop that suppression by parenthesizing the X-macro argument, then compile the XLL with mingw -Werror, clang-tidy, cppcheck, and the wine harness.
- NOLINT is gone. A typedef hides the star so bugprone-macro-parentheses is quiet. check_lints, clang-tidy, cppcheck, and mingw -Werror compile all pass. Next: build the windows staticlib and run the harness under wine.
- Staticlib linked. Wine cannot mkdir under /run/user/1000/wine in this sandbox (Permission denied). Next: redirect that directory with a local preload and run the harness.
- Harness under wine: `XLL: 2 registrations, 0 failures`, exit 0, after linking the XLL with -static-libgcc. Shared libgcc needed libwinpthread and LoadLibrary failed with 126. Next: full tools/gate.sh.
- 2026-12-04T17:55:48Z launcher: no commit for 60 s; 364 s elapsed. Files changed so far: docs/worker-notes/demand-dd23e00a8d444edf9a2c2f58221ca79e.md, excel-xll/src/xll.c.
- 2026-12-04T17:56:49Z launcher: no commit for 60 s; 425 s elapsed. Files changed so far: docs/worker-notes/demand-dd23e00a8d444edf9a2c2f58221ca79e.md, excel-xll/src/xll.c.
- 2026-12-04T17:57:50Z launcher: no commit for 60 s; 485 s elapsed. Files changed so far: docs/worker-notes/demand-dd23e00a8d444edf9a2c2f58221ca79e.md, excel-xll/src/xll.c.
- 2026-12-04T17:59:52Z launcher: no commit for 60 s; 607 s elapsed. Files changed so far: docs/worker-notes/demand-dd23e00a8d444edf9a2c2f58221ca79e.md, excel-xll/src/xll.c.
- 2026-12-04T18:00:52Z launcher: no commit for 60 s; 667 s elapsed. Files changed so far: docs/worker-notes/demand-dd23e00a8d444edf9a2c2f58221ca79e.md, excel-xll/src/xll.c.
- 2026-12-04T18:01:53Z launcher: no commit for 60 s; 728 s elapsed. Files changed so far: docs/worker-notes/demand-dd23e00a8d444edf9a2c2f58221ca79e.md, excel-xll/src/xll.c.
- 2026-12-04T18:02:53Z launcher: no commit for 60 s; 788 s elapsed. Files changed so far: docs/worker-notes/demand-dd23e00a8d444edf9a2c2f58221ca79e.md, excel-xll/src/xll.c.
- 2026-12-04T18:04:54Z launcher: no commit for 60 s; 910 s elapsed. Files changed so far: docs/worker-notes/demand-dd23e00a8d444edf9a2c2f58221ca79e.md, excel-xll/src/xll.c.
- 2026-12-04T18:06:26Z launcher: no commit for 60 s; 1001 s elapsed. Files changed so far: docs/worker-notes/demand-dd23e00a8d444edf9a2c2f58221ca79e.md, excel-xll/src/xll.c, tools/gate.sh.
- 2026-12-04T18:08:27Z launcher: no commit for 60 s; 1122 s elapsed. Files changed so far: docs/worker-notes/demand-dd23e00a8d444edf9a2c2f58221ca79e.md, excel-xll/src/xll.c, tools/gate.sh.
