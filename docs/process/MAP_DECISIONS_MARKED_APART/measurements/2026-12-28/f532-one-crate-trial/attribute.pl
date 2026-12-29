# Which function each test tie of the crate stands in, and whether that function's test failed once every name was renamed.
use strict; my ($fail,$left,@ties)=@ARGV; my (%f,%left,%c,%w); open F,$fail; while(<F>){chomp;$f{$_}=1}
open F,$left; while(<F>){chomp; $left{$_}=1}
my %file; for my $t (@ties){ open F,$t; while(<F>){ chomp; my ($p,$n,$name)=/^(.*?):(\d+): (.*) \(test\)$/ or next;
 $file{$p}//=do{open G,$p; [<G>]}; my $l=$file{$p}; my $line=$l->[$n-1]; my $k;
 if($left{$_}){ $k='identifier or path the program left' }
 elsif($line=~m{^\s*//}){ $k='comment' }
 else { my $fn='-'; my $test=0; for(my $i=$n-1;$i>=0;$i--){ if($l->[$i]=~/^\s*(?:pub(?:\([^)]*\))?\s+)?fn (\w+)/){ $fn=$1; $test=$i&&join('',@{$l}[($i>3?$i-3:0)..$i-1])=~/#\[test\]/; last } }
  $k=!$test?'shared helper or constant':$f{$fn}?'in a test that failed':'in a test that passed' }
 $c{$k}++; $w{$k}{$name}++; } }
for my $k (sort keys %c){ my $h=$w{$k}; my @n=sort{$h->{$b}<=>$h->{$a}}keys %$h; $#n=9 if @n>10; print "$c{$k}\t$k: ",join(', ',map{"$_ $h->{$_}"}@n),"\n" }
