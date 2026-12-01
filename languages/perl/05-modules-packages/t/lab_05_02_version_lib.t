use strict;
use warnings;
use Test::More;
use FindBin;
use lib "$FindBin::Bin/..", "$FindBin::Bin/../../lib";
use Lab::VersionLib qw(require_version with_lib_path our_version);

is(our_version(), '1.2.0');
ok(require_version('1.0.0'));
ok(!eval { require_version('9.0.0'); 1 });
my $saw = with_lib_path('/tmp', sub { $INC[0] });
is($saw, '/tmp');

done_testing;
