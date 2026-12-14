I will resolve the retained standalone CPAN packaging review failure.
I will inspect the fixture manifest and lint gate without changing fixture values.
I will preserve standalone tarball tests and validate with the project gate.
The lint gate scans the copied mc.rs as source; renamed only the bundled copy to mc.rs.txt and kept source-byte verification.
Lint standard v1 now passes; the first focused run saw a temporary formatter backup, which I removed. Fixture replay passes; the full gate is running.
The focused distribution test passes all 42 checks, including manifest completeness, strict version, and byte equality. The full gate has passed the retained lint failure.
