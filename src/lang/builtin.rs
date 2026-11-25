//! What every spec may write without defining it: the function words of English, the kinds of
//! item, and the grades. The kinds and grades are built-in terms, which a spec may define again.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use crate::model::dictionary::{Dictionary, Term, TermKind, TermStatus};
use crate::model::link::TermName;

/// The closed classes of English: articles, determiners, pronouns, prepositions, conjunctions,
/// the forms of `be`, `have` and `do`, the modals, negation, common adverbs of degree, time and
/// place, and number words. Content words come from the dictionary and the vocabulary.
pub const FUNCTION_WORDS: &[&str] = &[
    // articles and determiners
    "a", "an", "the", "this", "that", "these", "those", "each", "every", "all", "any", "some", "no",
    "none", "both", "either", "neither", "other", "others", "another", "such", "same", "own",
    "many", "much", "more", "most", "few", "fewer", "fewest", "less", "least", "several", "enough",
    "only", "whole", "half", "certain",
    // pronouns
    "i", "me", "my", "mine", "myself", "you", "your", "yours", "yourself", "he", "him", "his",
    "himself", "she", "her", "hers", "herself", "it", "its", "itself", "we", "us", "our", "ours",
    "ourselves", "they", "them", "their", "theirs", "themselves", "one", "ones", "oneself",
    "someone", "somebody", "something", "anyone", "anybody", "anything", "everyone", "everybody",
    "everything", "nobody", "nothing", "who", "whom", "whose", "which", "what", "whatever",
    "whichever", "whoever", "whomever",
    // prepositions
    "about", "above", "across", "after", "against", "along", "alongside", "amid", "among",
    "around", "as", "at", "before", "behind", "below", "beneath", "beside", "besides", "between",
    "beyond", "by", "despite", "down", "during", "except", "for", "from", "in", "inside", "into",
    "like", "near", "of", "off", "on", "onto", "out", "outside", "over", "past", "per", "since",
    "than", "through", "throughout", "till", "to", "toward", "towards", "under", "underneath",
    "unlike", "until", "up", "upon", "via", "with", "within", "without",
    // conjunctions and question words
    "and", "or", "but", "nor", "so", "yet", "if", "then", "else", "unless", "because", "although",
    "though", "while", "whereas", "whether", "once", "when", "whenever", "where", "wherever",
    "why", "how", "however", "otherwise",
    // be, have, do
    "be", "am", "is", "are", "was", "were", "been", "being", "have", "has", "had", "having", "do",
    "does", "did", "done", "doing",
    // modals (a statement uses none of them but SHALL; other texts may)
    "can", "cannot", "could", "may", "might", "must", "shall", "should", "will", "would", "ought",
    // negation and adverbs of degree, time and place
    "not", "never", "always", "also", "too", "very", "just", "again", "already", "still", "even",
    "ever", "here", "there", "now", "thus", "therefore", "hence", "instead", "twice", "often",
    "almost", "quite", "rather", "only", "else", "away", "back", "together", "apart", "first",
    "last", "next", "yes",
    // numbers
    "zero", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven",
    "twelve", "twenty", "thirty", "forty", "fifty", "hundred", "hundreds", "thousand",
    "thousands", "million", "millions", "second", "third", "fourth", "fifth",
];

/// The modal words: a statement says what is obliged with the keyword SHALL alone.
pub const MODAL_WORDS: &[&str] = &[
    "may", "must", "should", "would", "could", "can", "cannot", "might", "will", "shall", "ought",
];

/// Words that say less than they seem to: a statement says what it means instead.
pub const VAGUE_WORDS: &[&str] = &[
    "adequate",
    "adequately",
    "appropriate",
    "appropriately",
    "approximately",
    "easy",
    "easily",
    "efficient",
    "efficiently",
    "etc",
    "fast",
    "flexible",
    "generally",
    "normally",
    "optimal",
    "optimally",
    "quick",
    "quickly",
    "reasonable",
    "reasonably",
    "robust",
    "seamless",
    "seamlessly",
    "simple",
    "simply",
    "sufficient",
    "sufficiently",
    "typically",
    "usually",
    "user-friendly",
    "various",
];

fn noun(plural: &str, definition: &str) -> Term {
    Term {
        kind: TermKind::Noun {
            plural: Some(plural.to_owned()),
        },
        definition: definition.to_owned(),
        status: TermStatus::Approved,
    }
}

/// The built-in terms: the kinds of item and the two parts of a grade.
pub fn terms() -> &'static Dictionary {
    static TERMS: OnceLock<Dictionary> = OnceLock::new();
    TERMS.get_or_init(|| {
        let defs = [
            ("need", "needs", "What a group of users requires of the product, and why it matters to them."),
            ("non-goal", "non-goals", "What the product does not do, written down so that nobody builds it."),
            ("group", "groups", "A group of users with the needs the spec serves."),
            ("dimension", "dimensions", "A condition the product runs under, with its degrees from the mildest to the worst."),
            ("report", "reports", "A written account of what was found, with a grade, that items cite."),
            ("requirement", "requirements", "A statement of what the product does, in the pattern of a requirement, that the code meets."),
            ("decision", "decisions", "A choice between options, with the option chosen and why the others were not."),
            ("question", "questions", "A choice not taken yet, with its options."),
            ("assumption", "assumptions", "A claim about the world that the spec holds true without proof, with its grade."),
            ("spike", "spikes", "Work for a set time that answers a question and ends in a report."),
            ("confidence", "confidences", "How sure the spec is of a claim, from very low to very high."),
            ("likelihood", "likelihoods", "How probable a claim is, on the scale of the IPCC, given only at high confidence."),
        ];
        defs.into_iter()
            .map(|(name, plural, def)| (TermName(name.to_owned()), noun(plural, def)))
            .collect::<BTreeMap<_, _>>()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_kinds_of_item_are_built_in_terms() {
        for kind in crate::model::ItemKind::ALL {
            assert!(
                terms().contains_key(&TermName(kind.name().to_owned())),
                "{kind}"
            );
        }
    }
}
