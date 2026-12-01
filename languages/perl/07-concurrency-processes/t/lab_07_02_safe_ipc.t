use strict;
use warnings;
use Test::More;
use FindBin;
use lib "$FindBin::Bin/..", "$FindBin::Bin/../../lib";
use Lab::SafeIPC qw(capture_cmd);

my $r = capture_cmd('printf', '%s', 'hi');
is($r->{stdout}, 'hi');
is($r->{exit}, 0);

done_testing;
