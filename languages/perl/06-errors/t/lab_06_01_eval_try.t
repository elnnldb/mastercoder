use strict;
use warnings;
use Test::More;
use FindBin;
use lib "$FindBin::Bin/..", "$FindBin::Bin/../../lib";
use Lab::EvalTry qw(try_run wrap_error);

my $ok = try_run(sub { 2 + 2 });
is($ok->{ok}, 1);
is($ok->{value}, 4);
my $bad = try_run(sub { die "boom\n" });
is($bad->{ok}, 0);
like($bad->{error}, qr/boom/);
ok(!eval { wrap_error('ctx', sub { die "x\n" }); 1 });
like($@, qr/ctx: x/);

done_testing;
