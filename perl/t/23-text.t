package main;
use strict;
use warnings;
use Test2::V0;
use Carp qw(croak);
use FindBin;
use JSON::PP                  ();
use Math::RiceMath::Uncertain qw(format_uncertain parse_uncertain);
my $path = "$FindBin::Bin/../../tests/data/plain_api.tsv";
plan( skip_all => 'repository checkout required' ) if !-f $path;
open my $file, '<', $path or croak "cannot open data: $!";
my @lines = <$file>;
close $file or croak 'cannot close data';
my $count = 0;

# Given the shared text rows, when replayed, then output matches the data.
for my $line (@lines) {
    if ( $line =~ /\Aformat_uncertain[(]([^,]+),[ ]*([^,]+),.*Ok[(]"([^"]+)"/x ) {
        my ( $v, $u, $want ) = ( $1, $2, $3 );
        s/_//gx for $v, $u;
        is( format_uncertain( $v + 0, $u + 0 ), $want, 'format data replay' );
        $count++;
    }
    elsif ( $line =~ /\Aparse_uncertain[(]"([^"]+)".*Ok[(][(]([^,]+),[ ]*([^)]+)/x ) {
        my ( $text, $v, $u ) = ( $1, $2, $3 );
        my $got = parse_uncertain($text);
        is( $got->[0],                     $v + 0,                 'parse nominal replay' );
        is( sprintf( '%.15g', $got->[1] ), sprintf( '%.15g', $u ), 'parse spread replay' );
        $count++;
    }
}
is( $count, 4, 'all four text rows' );
for my $bad ( q{}, '1(2', '1+/- -2', '1junk' ) {
    like( dies { parse_uncertain($bad) }, qr/invalid/x, 'bad text rejected' );
}
like( dies { format_uncertain( 1, -1 ) }, qr/nonnegative/x, 'negative spread rejected' );
is( parse_uncertain( '1.5e3', 1 ), [ 1500, 100 ], 'implied last digit includes exponent' );

# A second route uses the independent decimal oracle for finite plain output.
my $oracle_path = "$FindBin::Bin/../../tests/fixtures/format.json";
open my $oracle, '<', $oracle_path or croak "cannot open decimal oracle: $!";
my @oracle_lines = <$oracle>;
close $oracle or croak 'cannot close decimal oracle';
my $oracle_count = 0;
for my $line (@oracle_lines) {
    my $row = JSON::PP->new->decode($line);
    next
        if !exists $row->{style}
        || $row->{style} ne 'PlusMinus'
        || $row->{exponent} ne 'Never'
        || $row->{always_sign};
    is( format_uncertain( @{$row}{qw(v u digits)} ), $row->{text}, 'decimal oracle replay' );
    $oracle_count++;
}
ok( $oracle_count > 0, 'independent decimal oracle has rows' );
done_testing;
1;
