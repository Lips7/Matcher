// Standalone cross-check against ordinary byte-exact substring search.
use matcher_rs::{Matcher,Transform,Match};

fn key(h: Match) -> (usize,usize,u32) {(h.start,h.end,h.id)}
fn main(){
    let (mut checked,mut bytes,mut dictionaries)=(0usize,0usize,0usize);
    let sizes=[2usize,16,17,24,32,48,63,64,65,88,96,100,101,128];
    let edges=[0usize,1,2,3,4,7,8,12,15,16,17,30,31,32,33,60,61,62,63,64,65,66,67,68,127,128,129,255,256,257,511,512,513,4094,4095,4096,4097,4102,8191,8192,8193,65536];
    for size in sizes {
        for alphabet in [
            "北京上海城市杭州欢迎你读者火车站台科技企业夏天秋冬春河流高楼大厦雨山水家文明古国和平".chars().collect::<Vec<_>>(),
            "abcdefghijkmnopqrstuvwxyzABCDE".chars().collect(),
            "שלוםתודהכיווןחדשבחלונותעוברתהתקשורתשבתבבוקר".chars().collect(),
            "東京한글город日本語ήλιοςمدينة🌐🚀🐈🍁åñüéçҩΔאבגד".chars().collect(),
            "aaBBCéß京都한国語🙂🐈かΩ서울🍁ā❤️ߊஜ".chars().collect(),
        ]{
            let mut seed=0xbb67ae8584caa73bu64;
            let mut pick=|n:usize|{seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);(seed>>32) as usize%n};
            let mut words=Vec::<String>::new();
            while words.len()<size {
                let mut w=(0..3+pick(6)).map(|_|alphabet[pick(alphabet.len())]).collect::<String>();
                if size==24 && words.is_empty(){w="界".to_owned();}
                if size==63 && words.len()==1{w=words[0].clone()+"追加";}
                if size==65 && words.len()==1{w=words[0].clone()+"A";}
                if size==88 && words.len()==1{w=format!("{}{}",words[0],"x".repeat(65-words[0].len()));}
                if size==96 && words.len()==1{w=format!("{}{}",words[0],"x".repeat(64-words[0].len()));}
                if !words.contains(&w){words.push(w);}
            }
            let matcher=words.iter().enumerate().fold(Matcher::builder(), |b,(id,w)|b.add_literal(id as u32*7+5,Transform::NONE,w.as_str())).build().unwrap();
            let mut docs=Vec::new();
            for len in edges {
                let word=&words[pick(size)];
                let make=|unit:&str, target:usize|{
                    let mut prefix=unit.repeat(target/unit.len());
                    prefix.push_str(&" ".repeat(target-prefix.len()));
                    prefix
                };
                let miss=make("廣🌈ㄘ",len);
                docs.push(miss.clone());
                docs.push(" ".repeat(len));
                docs.push(format!("{}{word}","a".repeat(len)));
                docs.push(format!("{miss}{word}"));
                docs.push(format!("{word}{miss}"));
                docs.push(format!("{}{}{}{}",make("初",len/2),word,make("✅",len/2),words[(size+1)/2]));
                let x=&words[0];
                let prefix=&x[..x.ceil_char_boundary(x.len().min(5))];
                docs.push(format!("{}{}{word}",make("空白",len/2),make(prefix,len/2)));
                docs.push(make(word,len));
            }
            for part in docs.chunks(19){
                let borrowed=part.iter().map(String::as_str).collect::<Vec<_>>();
                let any=matcher.batch_find_any(&borrowed);
                let exist=matcher.batch_is_match(&borrowed);
                let first=matcher.batch_find(&borrowed);
                let mut ids=matcher.batch_match_ids(&borrowed);
                let all=matcher.batch_find_all(&borrowed);
                for (j,text) in part.iter().enumerate(){
                    let mut expected=words.iter().enumerate().filter_map(|(id,w)|text.find(w).map(|s|(s,s+w.len(),id as u32*7+5))).collect::<Vec<_>>();
                    expected.sort_unstable();
                    let mut required=expected.iter().map(|k|k.2).collect::<Vec<_>>();
                    required.sort_unstable();
                    for result in [matcher.find(text),first[j]]{assert_eq!(result.map(key),expected.first().copied());}
                    for result in [matcher.find_any(text),any[j]]{assert_eq!(result.is_some(),!required.is_empty());if let Some(id)=result{assert!(required.contains(&id));}}
                    for result in [matcher.is_match(text),exist[j]]{assert_eq!(result,!required.is_empty());}
                    for result in [&mut matcher.match_ids(text),&mut ids[j]]{result.sort_unstable();assert_eq!(*result,required);}
                    for result in [&matcher.find_all(text),&all[j]]{let mut actual=result.iter().copied().map(key).collect::<Vec<_>>();actual.sort_unstable();assert_eq!(actual,expected);}
                    checked+=1; bytes+=text.len();
                }
            }
            dictionaries+=1;
        }
    }
    println!("Passed {checked} documents covering {bytes} bytes over {dictionaries} dictionaries across ten query contracts.");
}
