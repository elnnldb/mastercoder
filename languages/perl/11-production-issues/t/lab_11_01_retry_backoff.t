use strict;
use warnings;
use Test::More;
use FindBin;
use lib "$FindBin::Bin/..", "$FindBin::Bin/../../lib";
use Lab::RetryBackoff qw(retry_with);

my $n = 0;
my $v = retry_with(
    attempts => 3,
    sleep => sub {},
    code => sub { die "fail\n" if ++$n < 3; return 'ok' },
);
is($v, 'ok');
is($n, 3);
ok(!eval { retry_with(attempts => 2, sleep => sub {}, code => sub { die "x\n" }); 1 });

done_testing;
