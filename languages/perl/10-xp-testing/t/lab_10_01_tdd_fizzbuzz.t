use strict;
use warnings;
use Test::More;
use FindBin;
use lib "$FindBin::Bin/..", "$FindBin::Bin/../../lib";
use Lab::FizzBuzz qw(fizzbuzz);

is(fizzbuzz(1), '1');
is(fizzbuzz(3), 'Fizz');
is(fizzbuzz(5), 'Buzz');
is(fizzbuzz(15), 'FizzBuzz');

done_testing;
