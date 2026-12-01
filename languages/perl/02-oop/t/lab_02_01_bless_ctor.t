use strict;
use warnings;
use Test::More;
use FindBin;
use lib "$FindBin::Bin/..", "$FindBin::Bin/../../lib";
require "$FindBin::Bin/../lab_02_01_bless_ctor.pl";

my $c = Lab::Counter->new(0);
is($c->inc->inc(2)->value, 3);
ok(!eval { Lab::Counter->new('x'); 1 });

done_testing;
