use strict;
use warnings;
use Test::More;
use FindBin;
use lib "$FindBin::Bin/..", "$FindBin::Bin/../../lib";
use Lab::Deprecation qw(compute legacy_compute);

is(compute(3), 9);
my $w;
{
    local $SIG{__WARN__} = sub { $w = shift };
    is(legacy_compute(4), 16);
}
like($w, qr/deprecated/);
# second call: no new warn
$w = undef;
{ local $SIG{__WARN__} = sub { $w = shift }; legacy_compute(1); }
ok(!defined $w);

done_testing;
