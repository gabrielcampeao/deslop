use crate::finding::Category;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Entry {
    pub phrase: &'static str,
    pub replacement: &'static str,
    pub category: Category,
}

const fn stock(phrase: &'static str, replacement: &'static str) -> Entry {
    Entry {
        phrase,
        replacement,
        category: Category::StockPhrase,
    }
}

const fn drop(phrase: &'static str, category: Category) -> Entry {
    Entry {
        phrase,
        replacement: "",
        category,
    }
}

pub const ENTRIES: &[Entry] = &[
    stock("delve into", "explore"),
    stock("delves into", "explores"),
    stock("delving into", "exploring"),
    stock("delved into", "explored"),
    stock("delve", "dig"),
    stock("delves", "digs"),
    stock("delving", "digging"),
    stock("rich tapestry", "mix"),
    stock("tapestry", "mix"),
    stock("a testament to", "proof of"),
    stock("testament to", "proof of"),
    stock("leverage", "use"),
    stock("leverages", "uses"),
    stock("leveraging", "using"),
    stock("leveraged", "used"),
    stock("utilize", "use"),
    stock("utilizes", "uses"),
    stock("utilizing", "using"),
    stock("utilized", "used"),
    stock("utilization", "use"),
    stock("showcase", "show"),
    stock("showcases", "shows"),
    stock("showcasing", "showing"),
    stock("embark on", "start"),
    stock("embarking on", "starting"),
    stock("seamless", "smooth"),
    stock("seamlessly", "smoothly"),
    stock("robust", "solid"),
    stock("meticulous", "careful"),
    stock("meticulously", "carefully"),
    stock("commendable", "good"),
    stock("intricate", "complex"),
    stock("intricacies", "details"),
    stock("pivotal", "key"),
    stock("paramount", "vital"),
    stock("furthermore", "also"),
    stock("moreover", "also"),
    stock("additionally", "also"),
    stock("in the realm of", "in"),
    stock("navigate the complexities of", "handle"),
    stock("navigating the complexities of", "handling"),
    stock("a myriad of", "many"),
    stock("myriad", "many"),
    stock("a plethora of", "many"),
    stock("game changer", "big shift"),
    stock("unlock the potential of", "make use of"),
    stock("unleash the power of", "use"),
    stock("elevate", "improve"),
    stock("elevates", "improves"),
    stock("foster", "build"),
    stock("fosters", "builds"),
    stock("harness", "use"),
    stock("harnessing", "using"),
    stock("bustling", "busy"),
    stock("vibrant", "lively"),
    stock("underscore", "stress"),
    stock("underscores", "stresses"),
    stock("ever evolving landscape", "field"),
    stock("realm", "area"),
    drop("it's important to note that", Category::Filler),
    drop("it is important to note that", Category::Filler),
    drop("it's worth noting that", Category::Filler),
    drop("it is worth noting that", Category::Filler),
    drop("it's crucial to remember that", Category::Filler),
    drop("in conclusion", Category::Filler),
    drop("in summary", Category::Filler),
    drop("to summarize", Category::Filler),
    drop("at the end of the day", Category::Filler),
    drop("in today's digital age", Category::Filler),
    drop("in today's world", Category::Filler),
    drop("let's dive in", Category::Filler),
    drop("let's dive into it", Category::Filler),
    drop("without further ado", Category::Filler),
    drop("needless to say", Category::Filler),
    drop("it goes without saying that", Category::Filler),
    drop("great question!", Category::Sycophancy),
    drop("great question", Category::Sycophancy),
    drop("what a great question!", Category::Sycophancy),
    drop("certainly!", Category::Sycophancy),
    drop("absolutely!", Category::Sycophancy),
    drop("of course!", Category::Sycophancy),
    drop("i hope this helps!", Category::Sycophancy),
    drop("i hope this helps.", Category::Sycophancy),
    drop("i hope this helps", Category::Sycophancy),
    drop("feel free to reach out!", Category::Sycophancy),
    drop("feel free to reach out.", Category::Sycophancy),
    drop("as an ai language model,", Category::Sycophancy),
    drop("as an ai language model", Category::Sycophancy),
    drop("i'd be happy to help!", Category::Sycophancy),
    drop("i'd be happy to help.", Category::Sycophancy),
    drop("you're absolutely right!", Category::Sycophancy),
    drop("you're absolutely right.", Category::Sycophancy),
    drop("excellent point!", Category::Sycophancy),
    drop("it could be argued that", Category::Hedging),
    drop("arguably", Category::Hedging),
    drop("to some extent", Category::Hedging),
];

#[must_use]
pub fn match_at(lower: &str, original: &str, index: usize) -> Option<&'static Entry> {
    if !original.is_char_boundary(index) {
        return None;
    }
    if original[..index]
        .chars()
        .next_back()
        .is_some_and(is_word_char)
    {
        return None;
    }
    let rest = lower.get(index..)?;
    ENTRIES
        .iter()
        .filter(|entry| rest.starts_with(entry.phrase))
        .filter(|entry| {
            let end = index + entry.phrase.len();
            let needs_boundary = entry.phrase.chars().next_back().is_some_and(is_word_char);
            !needs_boundary
                || original
                    .get(end..)
                    .and_then(|tail| tail.chars().next())
                    .is_none_or(|next| !is_word_char(next))
        })
        .max_by_key(|entry| entry.phrase.len())
}

#[must_use]
pub fn is_word_char(character: char) -> bool {
    character.is_alphanumeric() || character == '_'
}
