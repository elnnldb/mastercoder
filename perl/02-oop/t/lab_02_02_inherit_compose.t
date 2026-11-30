use strict;
use warnings;
use Test::More;
use FindBin;
use lib "$FindBin::Bin/..", "$FindBin::Bin/../../lib";
require "$FindBin::Bin/../lab_02_02_inherit_compose.pl";

my $d = Lab::Dog->new('Rex');
is($d->speak, 'woof');
is($d->name, 'Rex');
my @log;
my $svc = Lab::Service->new(logger => sub { push @log, $_[0] });
is($svc->run('hi'), 1);
is_deeply(\@log, ['hi']);

done_testing;
