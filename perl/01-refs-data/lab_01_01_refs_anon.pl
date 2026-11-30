# Lab 01-01 — refs anon
#
# WHY: References build nested structures; forgetting -> or accidental flatten loses data.
# WORKED EXAMPLE: make_person->name; nest counts; deref arrayref safely
# HARD MODE: Wipe subs; rebuild blind.
#
package Lab::RefsAnon;
use strict;
use warnings;
use Exporter 'import';
our @EXPORT_OK = qw(make_person nest_push get_path);

sub make_person {
    my ($name, $age) = @_;
    return { name => $name, age => $age, tags => [] };
}

sub nest_push {
    my ($person, $tag) = @_;
    push @{ $person->{tags} }, $tag;
    return $person;
}

# Walk hash/array path: get_path($h, 'a', 0, 'b')
sub get_path {
    my ($node, @path) = @_;
    for my $p (@path) {
        return undef unless defined $node;
        if (ref $node eq 'HASH') {
            $node = $node->{$p};
        } elsif (ref $node eq 'ARRAY') {
            $node = $node->[$p];
        } else {
            return undef;
        }
    }
    return $node;
}

1;
