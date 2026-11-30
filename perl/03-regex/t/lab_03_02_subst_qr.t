use strict;
use warnings;
use Test::More;
use FindBin;
use lib "$FindBin::Bin/..", "$FindBin::Bin/../../lib";
use Lab::SubstQr qw(redact_secrets compile_word_re);

is(redact_secrets('password=s3cret ok'), '[REDACTED] ok');
my $re = compile_word_re('cat');
ok('the Cat sat' =~ $re);
ok('caterpillar' !~ $re);

done_testing;
