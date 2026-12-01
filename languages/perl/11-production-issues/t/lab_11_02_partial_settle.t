use strict;
use warnings;
use Test::More;
use FindBin;
use lib "$FindBin::Bin/..", "$FindBin::Bin/../../lib";
use Lab::PartialSettle qw(settle);

my $r = settle([1, 0, 3], sub {
    my ($n) = @_;
    die "zero\n" if $n == 0;
    return $n * 2;
});
is(scalar @{ $r->{ok} }, 2);
is(scalar @{ $r->{err} }, 1);
is($r->{err}[0]{index}, 1);

done_testing;
