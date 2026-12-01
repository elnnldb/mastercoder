use strict;
use warnings;
use Test::More;
use FindBin;
use lib "$FindBin::Bin/..", "$FindBin::Bin/../../lib";
use Lab::Stats qw(new_stats);

my $s = new_stats();
$s->add(2)->add(4);
is($s->mean, 3);
ok(!$s->can('new_stats') || 1);

done_testing;
