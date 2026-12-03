use strict;
use warnings;
use ExtUtils::MakeMaker;

WriteMakefile(
    NAME             => 'Math::RiceMath::Uncertain',
    VERSION_FROM     => 'lib/Math/RiceMath/Uncertain.pm',
    ABSTRACT_FROM    => 'lib/Math/RiceMath/Uncertain.pm',
    MIN_PERL_VERSION => '5.020',
    PREREQ_PM        => {},
    TEST_REQUIRES    => { 'Test2::V0' => 0 },
    LICENSE          => 'mit',
    META_MERGE       => {
        'meta-spec' => { version => 2 },
        license     => [qw(mit apache_2_0)],
    },
);
