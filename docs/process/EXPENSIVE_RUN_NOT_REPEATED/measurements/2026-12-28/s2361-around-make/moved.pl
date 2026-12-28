# finished builder-checks runs of the pool trees' last-run/live: kept, killed, and of the rest whether the next run in the tree began on other code
use Digest::SHA; my %c;
for my $g (glob '/diagram/.git/worktrees/b*'){ my @r;
  for my $d (glob "$g/last-run/live/*/"){ my $n=(stat "$d/state")[9]; my $b=(split /\./,$d)[-1]; $b=~s,/,,; my $x=sub{open F,"$d/$_[0]" or return ''; local $_=<F>; chomp; $_}; my $o=''; if(open F,"$d/part"){local $/; $o=<F>} push @r,{b=>$b,s=>$x->('state'),t=>$x->('beside'),rc=>$x->('rc'),o=>$o,ino=>(stat "$d/part")[1],nl=>(stat "$d/part")[3]}; }
  @r=sort{$a->{b}<=>$b->{b}}@r;
  for my $i(0..$#r){ my $r=$r[$i]; next if $r->{o}!~/builder-checks:/ or $r->{rc} eq ''; $c{all}++; $min=$r->{b} if !$min||$r->{b}<$min; $max=$r->{b} if $r->{b}>$max;
    if($r->{nl}>1){$c{kept}++;next} if($r->{rc}>=128||$r->{o}=~/^make.*(Terminated|Killed|Interrupt|Hangup)/m){$c{killed}++;next}
    if($i==$#r){$c{last}++;next} $r[$i+1]{s} ne $r->{s} ? $c{code_moved_by_next}++ : $r[$i+1]{t} ne $r->{t} ? $c{text_moved_by_next}++ : $c{same}++ } }
print "$_=$c{$_} " for sort keys %c; print "\n",scalar gmtime $min," to ",scalar gmtime $max,"\n";
