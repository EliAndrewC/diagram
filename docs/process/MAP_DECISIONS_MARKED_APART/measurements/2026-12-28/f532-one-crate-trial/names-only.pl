# Renames the map project's words inside the string literals and comments of the Rust test files named; never an identifier.
use strict; my %w=('kuwabata'=>'millbrook','inashiro'=>'northford','ochiba'=>'eastlea','shrine'=>'tower','village'=>'town','magistracy'=>'office');
my $re=join '|', map quotemeta, sort {length $b<=>length $a} keys %w; my $n=0;
sub r{my $t=shift; $t=~s/($re)/$n++;$w{$1}/ge; $t}
for my $f (@ARGV){ local $/; open my $h,'<',$f; my $s=<$h>; close $h;
 $s=~s{(//[^\n]*|r(\#+)".*?"\2|"(?:\\.|[^"\\])*"|'(?:\\.|[^'\\])')}{r($1)}gse;
 open $h,'>',$f; print $h $s; close $h }
print "$n names\n";
