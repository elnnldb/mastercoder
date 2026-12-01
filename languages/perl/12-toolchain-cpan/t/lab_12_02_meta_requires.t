use strict;
use warnings;
use Test::More;
use FindBin;
use lib "$FindBin::Bin/..", "$FindBin::Bin/../../lib";
use Lab::MetaRequires qw(check_requires);

my $r = check_requires({ 'Foo' => 1.2, 'Bar' => 0 }, { Foo => 1.5, Bar => 0 });
ok($r->{ok});
my $bad = check_requires({ 'Foo' => 2.0 }, { Foo => 1.0 });
ok(!$bad->{ok});

done_testing;
