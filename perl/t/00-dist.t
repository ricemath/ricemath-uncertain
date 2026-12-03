package main;

use strict;
use warnings;
use Test2::V0;
use Carp qw(croak);
use File::Find;
use File::Spec;
use FindBin;

my $root          = File::Spec->catdir( $FindBin::Bin, File::Spec->updir );
my $manifest_file = File::Spec->catfile( $root, 'MANIFEST' );

open my $fh, '<', $manifest_file or croak "cannot open $manifest_file: $!";
my @listed = grep {length} map {s/\s+.*\z//xr} <$fh>;
close $fh;

my @found;
find(
    {   no_chdir => 1,
        wanted   => sub {
            return if -d $File::Find::name;
            my $rel = File::Spec->abs2rel( $File::Find::name, $root );
            $rel =~ s{\\}{/}xg;
            return if $rel =~ m{\A(?:blib|pm_to_blib|Makefile\z|MYMETA|META\.)}x;
            push @found, $rel;
        },
    },
    $root
);

is( [ sort @found ], [ sort @listed ], 'MANIFEST lists every file of perl/ and no other' );
ok( -e File::Spec->catfile( $root, $_ ), "listed file exists: $_" ) for @listed;

my $cargo = File::Spec->catfile( $root, File::Spec->updir, 'Cargo.toml' );
open my $cfh, '<', $cargo or croak "cannot open $cargo: $!";
my $cargo_version;
while ( my $line = <$cfh> ) {
    if ( $line =~ m{\A version \s* = \s* "([^"]+)"}x ) { $cargo_version = $1; last }
}
close $cfh;

ok( lives { require Math::RiceMath::Uncertain; }, 'module loads' );
is( $Math::RiceMath::Uncertain::VERSION, $cargo_version, 'VERSION equals Cargo.toml version' );

done_testing;

1;
