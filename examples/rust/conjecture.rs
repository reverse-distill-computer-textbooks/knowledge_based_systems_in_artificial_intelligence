//! Discover bounded implications; a survivor is not a proof.
fn features(n:u32)->[bool;4]{[n%2==0,n%4==0,n%3==0,n<=4]}
fn counter(a:usize,b:usize,lo:u32,hi:u32)->Option<u32>{
    (lo..=hi).find(|&n|features(n)[a]&&!features(n)[b])
}
fn main(){
    for a in 0..4 {for b in 0..4 {
        if a!=b && (1..=4).any(|n|features(n)[a]) && counter(a,b,1,4).is_none(){
            println!("{a}->{b}: {}",counter(a,b,5,16).map_or_else(||"unrefuted".into(),|w|w.to_string()));
        }
    }}
}
#[test] fn compare_sets(){
    use std::collections::BTreeSet;
    let ps:[fn(u32)->bool;4]=[|n|n%2==0,|n|n%4==0,|n|n%3==0,|n|n<5];
    for hi in 1..=64{
        let groups=ps.map(|p|(1..=hi).filter(|&n|p(n)).collect::<BTreeSet<_>>());
        for a in 0..4{for b in 0..4{
            assert_eq!(counter(a,b,1,hi),groups[a].difference(&groups[b]).next().copied());
        }}
    }
    assert_eq!(counter(0,3,5,16),Some(6));
}
