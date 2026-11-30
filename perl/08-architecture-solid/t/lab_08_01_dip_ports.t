use strict;
use warnings;
use Test::More;
use FindBin;
use lib "$FindBin::Bin/..", "$FindBin::Bin/../../lib";
require "$FindBin::Bin/../lab_08_01_dip_ports.pl";

my $led = Lab::InMemoryLedger->new;
$led->credit('a', 100);
my $svc = Lab::TransferService->new($led);
$svc->transfer('a', 'b', 40);
is($led->balance('a'), 60);
is($led->balance('b'), 40);

done_testing;
