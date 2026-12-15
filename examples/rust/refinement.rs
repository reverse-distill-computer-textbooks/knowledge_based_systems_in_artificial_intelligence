//! Find smallest added premise sets consistent with labeled snapshots.
fn fits(rule:u8, observed:u8, wanted:bool)->bool{
    (rule & observed == rule)==wanted
}
fn refine(base:u8, examples:&[(u8,bool)])->Vec<u8>{
    let good:Vec<_>=(0..8).filter(|&m|m&base==base &&
        examples.iter().all(|&(x,y)|fits(m,x,y))).collect();
    good.iter().copied().filter(|&m|!good.iter().any(|&k|k!=m&&k&m==k)).collect()
}
fn main(){
    print!("minimal premises:");
    for m in refine(1,&[(7,true),(1,false)]) {print!(" {m}");}
    println!();
}
#[test] fn all_labelings(){
    for labels in 0u16..256{
        let examples:Vec<_>=(0..8).map(|x|(x,labels>>x&1!=0)).collect();
        for base in 0..8{
            let exact:Vec<_>=(0..8).filter(|&m|m|base==m &&
                (0..8).filter(|&x|m|x==x).map(|x|1u16<<x).sum::<u16>()==labels).collect();
            assert_eq!(refine(base,&examples),exact);
        }
    }
    assert_eq!(refine(1,&[(7,true),(1,false)]),vec![3,5]);
}
