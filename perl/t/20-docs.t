package main;

use strict;
use warnings;
use Test2::V0;
use Carp qw(croak);
use File::Spec;
use FindBin;

my $root     = File::Spec->catdir( $FindBin::Bin, File::Spec->updir );
my $doc_file = File::Spec->catfile( $root, File::Spec->updir, 'docs', 'perl.md' );
my $script   = File::Spec->catfile( $root, 'examples', 'example.pl' );
my $lib      = File::Spec->catdir( $root, 'lib' );

sub slurp {
    my ($path) = @_;
    open my $fh, '<', $path or croak "cannot open $path: $!";
    local $/ = undef;
    my $text = <$fh>;
    close $fh or croak "cannot close $path: $!";
    return $text;
}

my $doc  = slurp($doc_file);
my $code = slurp($script);

my ($perl_block) = $doc =~ m{^```perl\n(.*?)^```\n}msx;
is( $perl_block, $code, 'the perl block of the document equals the script' );

my $marker = '<!-- expected output of perl/examples/example.pl -->';
my ($expected) = $doc =~ m{\Q$marker\E\n\n```text\n(.*?)^```\n}msx;
ok( defined $expected, 'the document has the marker and a text block' );

open my $pipe, '-|', $^X, "-I$lib", $script or croak "cannot run $script: $!";
my $output = do { local $/ = undef; <$pipe> };
ok( close($pipe), 'the example exits with status 0' );

my @want = split /\n/x, $expected // q{};
my @got  = split /\n/x, $output;
for my $i ( 0 .. ( @want > @got ? $#want : $#got ) ) {
    is( $got[$i], $want[$i], 'output line ' . ( $i + 1 ) . ' equals the document' );
}

require Math::RiceMath::Uncertain;
for my $name (@Math::RiceMath::Uncertain::EXPORT_OK) {
    ok( index( $doc, "`$name`" ) >= 0, "the document names $name" );
}

done_testing;

1;
