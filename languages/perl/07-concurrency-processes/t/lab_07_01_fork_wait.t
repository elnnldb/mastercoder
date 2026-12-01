use strict;
use warnings;
use Test::More;
use FindBin;
use lib "$FindBin::Bin/..", "$FindBin::Bin/../../lib";
use Lab::ForkWait qw(run_child exit_code);

is(exit_code(0), 0);
is(exit_code(256), 1);
is(run_child(sub { 0 }), 0);
is(run_child(sub { 7 }), 7);

done_testing;
