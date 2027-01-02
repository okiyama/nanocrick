#!/usr/bin/perl
# gen_marks2.pl : the rows of MARKS.txt for the late work list, from
#   late/wanted.txt (ids), late/candidates.tsv minus late/exclude.tsv (the tests of `version_6` by id),
#   late/lines.tsv (plant -> ids), logs/late/plants/NAME.log, late/by-hand.tsv (id, kind, test, plant, note).
# One row for each id and each plant that names it:
#   id | program | proved again | reds | tests that go red (first four) | message of the first | plant | how it is known at 6
# "reds" counts the red tests that cite the id; a plant that no such test saw is SILENT.
use strict; my $N = "$ENV{HOME}/projects/nanocrick-notes/out/v6/O6"; my $L = "$N/late";
my (%skip, %cites, %plants, %diff, %hand, @wanted, %extra);
if (open(my $x, "<", "$L/extra.tsv")) { while (<$x>) { chomp; my ($id, $prog, $t) = split /\t/; $extra{$id}{$t} = 1; } }
if (open(my $e, '<', "$L/exclude.tsv")) { while (<$e>) { chomp; my ($f, $t) = split /\t/; $skip{"$f\t$t"} = 1; } }
open(my $c, '<', "$L/candidates.tsv") or die;
while (<$c>) { chomp; my ($f, $t, $ids) = split /\t/; next if $skip{"$f\t$t"}; for (split / /, $ids) { (my $s = $_) =~ s/^RULES-//; $cites{$s}{$t} = 1; } }
open(my $l, '<', "$L/lines.tsv") or die;
while (<$l>) { chomp; my ($name, $ids) = split /\t/; push @{$plants{$_}}, $name for split /,/, $ids; }
if (open(my $h, '<', "$L/by-hand.tsv")) { while (<$h>) { chomp; next if /^#/ || !/\S/; my ($id, @rest) = split /\t/; push @{$hand{$id}}, [@rest]; } }
open(my $w, '<', "$L/wanted.txt") or die; while (<$w>) { chomp; s/^RULES-//; push @wanted, $_; }
push @wanted, map { "STANDIN-0$_" } 25, 76 .. 85;
my %again = ('PROOF-207' => 'yes');
sub reds { # plant name -> (list of red test names, first message by test)
    my ($name) = @_; my (@red, %msg, $cur);
    open(my $in, '<', "$N/logs/late/plants/$name.log") or return (undef);
    while (<$in>) {
        push @red, $1 if /^test (\S+) \.\.\. FAILED/;
        $cur = $1 if /^---- (\S+) stdout ----/;
        if (/panicked at/ && $cur && !$msg{$cur}) { my $m = <$in>; chomp $m; $msg{$cur} = substr($m, 0, 150); }
        $diff{$name} //= $1 if /^> \s*(.*)/;
    }
    return (\@red, \%msg);
}
my ($rows, $silent, $none) = (0, 0, 0); my (%state, %kind);
for my $id (@wanted) {
    my $long = $id =~ /^PROOF/ ? $id : "RULES-$id"; my $again = $again{$id} // 'no'; my $ok = 0;
    for my $h (@{$hand{$id} || []}) { my ($kind, $test, $plant, $note) = @$h; $kind{$id}{$kind =~ /^not a line/ ? "not a line of version 6" : $kind} = 1; print "$long | oracle | $again | - | $test | $note | $plant | $kind\n"; $rows++; $ok = 1 if $kind !~ /^OPEN/; }
    for my $name (@{$plants{$id} || []}) {
        my ($red, $msg) = reds($name);
        if (!defined $red) { print "$long | oracle | $again | NOT RUN | - | - | $name | -\n"; $rows++; next; }
        my @mine = $id =~ /^STANDIN/ ? @$red : grep { my $t = $_; $t =~ s/^.*version_6:://; (/version_6::/ && $cites{$id}{$t}) || $extra{$id}{$_} } @$red;
        my $how = $id =~ /^STANDIN/ ? 'test of version 6' : 'old test run at 6';
        $how = 'test of version 6' if @mine && !grep { !$extra{$id}{$_} } @mine;
        $kind{$id}{$how} = 1 if @mine;
        if (!@mine) { print "$long | oracle | $again | SILENT | - | - | $name: $diff{$name} | $how\n"; $silent++; $rows++; next; }
        my @first = @mine[0 .. ($#mine < 3 ? $#mine : 3)];
        print "$long | oracle | $again | " . scalar(@mine) . " | @first | $msg->{$mine[0]} | $name: $diff{$name} | $how\n"; $rows++; $ok = 1;
    }
    $state{$id} = $ok; $none++ unless $ok;
}
print STDERR "$rows rows, $silent silent plant rows, $none ids without a red plant or a row by hand: " . join(' ', grep { !$state{$_} } @wanted) . "\n";
open(my $o, '<', "$L/owed.txt") or die; my (%by, $n);
while (<$o>) { chomp; s/^RULES-//; $n++; my $k = join(' + ', sort keys %{$kind{$_} || {}}) || 'NONE'; $by{$k}++; }
print STDERR "the $n owed lines by evidence: " . join('; ', map { "$by{$_} $_" } sort keys %by) . "\n";
