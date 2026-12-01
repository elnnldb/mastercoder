use strict;
use warnings;
use Test::More;
use FindBin;
use lib "$FindBin::Bin/..", "$FindBin::Bin/../../lib";
use Lab::OcpStrategies qw(register_discount price_with);

is(price_with(100, 'none'), 100);
is(price_with(100, 'percent', 10), 90);
register_discount('half', sub { $_[0] / 2 });
is(price_with(80, 'half'), 40);

done_testing;
