use strict;
use warnings;
use Test::More;
use FindBin;
use lib "$FindBin::Bin/..", "$FindBin::Bin/../../lib";
use Lab::MiddlewareChain qw(compose);

my @log;
my $auth = sub {
    my ($next) = @_;
    return sub {
        my ($ctx) = @_;
        return { status => 401 } unless $ctx->{token};
        return $next->($ctx);
    };
};
my $logger = sub {
    my ($next) = @_;
    return sub {
        my ($ctx) = @_;
        push @log, $ctx->{path};
        return $next->($ctx);
    };
};
my $app = compose($logger, $auth, sub { my ($c) = @_; { status => 200, path => $c->{path} } });
is($app->({ path => '/x' })->{status}, 401);
is_deeply($app->({ path => '/y', token => 't' }), { status => 200, path => '/y' });
is_deeply(\@log, ['/x', '/y']);

done_testing;
