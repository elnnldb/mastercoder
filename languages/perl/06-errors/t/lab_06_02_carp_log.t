use strict;
use warnings;
use Test::More;
use FindBin;
use lib "$FindBin::Bin/..", "$FindBin::Bin/../../lib";
use Lab::CarpLog qw(log_event require_positive);

like(log_event(level => 'info', msg => 'hi', ts => 1), qr/level=info/);
is(require_positive(3), 3);
ok(!eval { require_positive(0); 1 });
like($@, qr/must be positive/);

done_testing;
