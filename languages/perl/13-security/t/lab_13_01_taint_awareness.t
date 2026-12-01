use strict;
use warnings;
use Test::More;
use FindBin;
use lib "$FindBin::Bin/..", "$FindBin::Bin/../../lib";
use Lab::TaintAwareness qw(untaint_path is_safe_token);

ok(is_safe_token('abc_1'));
ok(!is_safe_token('a;b'));
is(untaint_path('var/log/app'), 'var/log/app');
ok(!untaint_path('../etc/passwd'));
ok(!untaint_path('a|b'));

done_testing;
