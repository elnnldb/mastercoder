# Lab 09-01 — factory parsers
#
# WHY: Factory selects parser by content-type; callers stay free of switch soup.
# WORKED EXAMPLE: parse('json', ...) / parse('kv', ...)
# HARD MODE: Wipe subs; rebuild blind.
#
package Lab::FactoryParsers;
use strict;
use warnings;
use Exporter 'import';
our @EXPORT_OK = qw(parse);

my %PARSERS = (
    json => sub {
        my ($s) = @_;
        # minimal: {"a":1} style one-level ints/strings
        my %h;
        while ($s =~ /"(\w+)"\s*:\s*(?:"([^"]*)"|(\d+))/g) {
            $h{$1} = defined $2 ? $2 : 0+$3;
        }
        return \%h;
    },
    kv => sub {
        my ($s) = @_;
        my %h;
        for my $pair (split /\s+/, $s) {
            my ($k, $v) = split /=/, $pair, 2;
            $h{$k} = $v if defined $k;
        }
        return \%h;
    },
);

sub parse {
    my ($type, $text) = @_;
    my $p = $PARSERS{$type} or die "no parser $type";
    return $p->($text);
}

1;
