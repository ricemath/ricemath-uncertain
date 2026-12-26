start: read AGENTS.md, check which of r java csharp perl exist, read capi ratio interval header
plan: R, Java, C# call C fn; Perl is pure-Perl (AGENTS 8) so port ratio.rs in Perl. then tests/features + bdd step module, docs, CHANGELOG
R: C glue, R fns, NAMESPACE, coverage test edited; next R test+docs, then java
R done+committed (tests pass). next java
Java done+committed. next C#
C# done+committed. next Perl (port src/ratio.rs), then docs, feature+bdd, changelog
Perl port+tests pass; next lint perl, docs (functions.md, guide, r/java/csharp pages), feature+bdd, CHANGELOG
docs written; next feature+bdd, run readme/doc tests, rerun r/java tests
all done, committed
