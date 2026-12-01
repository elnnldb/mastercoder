# Lab 09-02 — middleware chain
#
# WHY: Middleware chain composes cross-cutting concerns without decorating every handler.
# WORKED EXAMPLE: wrap logging+auth around handler
# HARD MODE: Wipe subs; rebuild blind.
#
package Lab::MiddlewareChain;
use strict;
use warnings;
use Exporter 'import';
our @EXPORT_OK = qw(compose);

sub compose {
    my (@layers) = @_; # each: sub ($next) { sub ($ctx) { ... } }
    my $handler = pop @layers;
    for my $layer (reverse @layers) {
        $handler = $layer->($handler);
    }
    return $handler;
}

1;
