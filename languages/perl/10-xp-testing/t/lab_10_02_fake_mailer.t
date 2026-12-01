use strict;
use warnings;
use Test::More;
use FindBin;
use lib "$FindBin::Bin/..", "$FindBin::Bin/../../lib";
require "$FindBin::Bin/../lab_10_02_fake_mailer.pl";

my $fake = Lab::FakeMailer->new;
my $n = Lab::Notifier->new($fake);
$n->welcome('a@b.co');
is($fake->sent->[0]{to}, 'a@b.co');
is($fake->sent->[0]{subject}, 'Welcome');

done_testing;
