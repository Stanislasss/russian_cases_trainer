//! Sentence frames for the sentence game: a short Russian sentence with one slot,
//! filled with a noun from the word list. The frame decides the case and why
//! (`reason`, one of the frontend's case uses), so a wrong guess can be explained.
//!
//! Each frame names the groups of nouns that make sense in it
//! ([`crate::sentence_words`]); the noun is then picked at random from them.

use crate::grammar::{Case, Locale, Number};
use crate::noun_phrase::{NounForms, NounSlot, capitalize};
use crate::sentence_words::{self as words, Words};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Template {
    pub id: &'static str,
    /// Stress-marked Russian before and after the slot.
    pub before: &'static str,
    pub after: &'static str,
    pub case: Case,
    /// Why this case: a use id of `case` in `frontend/src/shared/grammar/cases.ts`.
    pub reason: &'static str,
    /// The groups of nouns that fit, and in which numbers.
    pub words: &'static [(&'static Words, &'static [Number])],
    /// en, fr, de; a slot in braces marks the noun and says which article and
    /// case it takes there (`{the}`, `{à le}`, `{der:dat}`: see
    /// [`NounSlot::parse`]). Russian needs none.
    pub translations: [(Locale, &'static str); 3],
}

const BOTH: &[Number] = &[Number::Singular, Number::Plural];
const SINGULAR: &[Number] = &[Number::Singular];
const PLURAL: &[Number] = &[Number::Plural];

impl Template {
    /// The dictionary forms of the nouns that fit in `number`.
    pub fn words_in(&self, number: Number) -> impl Iterator<Item = &'static str> {
        self.words
            .iter()
            .filter(move |(_, numbers)| numbers.contains(&number))
            .flat_map(move |(words, _)| words.in_number(number))
    }

    /// Whether the noun `lemma` (no stress marks) fits in `number`.
    pub fn takes(&self, lemma: &str, number: Number) -> bool {
        self.words_in(number).any(|w| w == lemma)
    }

    /// The text before the slot for a given form: о becomes об before a vowel
    /// (об окне́, об у́лице), с becomes со before some clusters (со студе́нтом).
    pub fn before_for(&self, form: &str) -> String {
        let starts_with_vowel = form
            .chars()
            .next()
            .is_some_and(|c| "аэиоуАЭИОУ".contains(c));
        if let Some(start) = self.before.strip_suffix(" о ")
            && starts_with_vowel
        {
            return format!("{start} об ");
        }
        if let Some(start) = self.before.strip_suffix(" с ")
            && takes_so(form)
        {
            return format!("{start} со ");
        }
        self.before.to_owned()
    }

    /// The translation in `locale`, split around its slot: (before, slot, after).
    fn split(&self, locale: Locale) -> Option<(&'static str, &'static str, &'static str)> {
        let text = self.translations.iter().find(|(l, _)| *l == locale)?.1;
        let (before, rest) = text.split_once('{')?;
        let (slot, after) = rest.split_once('}')?;
        Some((before, slot, after))
    }

    /// The translation in `locale` with `___` where the noun goes.
    pub fn frame(&self, locale: Locale) -> Option<String> {
        let (before, _, after) = self.split(locale)?;
        Some(format!("{before}___{after}"))
    }

    /// The noun as it goes into the translation in `locale`, article included
    /// ("au chien", "den Hunden"); capitalised at the start of the sentence.
    pub fn noun_phrase(&self, noun: &NounForms, number: Number) -> Option<String> {
        let (before, slot, _) = self.split(noun.locale)?;
        let phrase = NounSlot::parse(noun.locale, slot)?.phrase(noun, number);
        Some(if before.is_empty() {
            capitalize(&phrase)
        } else {
            phrase
        })
    }
}

/// Whether с is со before `form`: before щ, and с, з, ш, ж with another consonant
/// (со студе́нтом, со шко́льником, but с сы́ном).
fn takes_so(form: &str) -> bool {
    let mut letters = form.chars().flat_map(char::to_lowercase);
    match (letters.next(), letters.next()) {
        (Some('щ'), _) => true,
        (Some('с' | 'з' | 'ш' | 'ж'), Some(next)) => !"аэиоуыяеёю".contains(next),
        _ => false,
    }
}

macro_rules! t {
    ($id:literal, $before:literal, $after:literal, $case:ident.$reason:ident, $words:expr,
     en: $en:literal, fr: $fr:literal, de: $de:literal) => {
        Template {
            id: $id,
            before: $before,
            after: $after,
            case: Case::$case,
            reason: stringify!($reason),
            words: $words,
            translations: [(Locale::En, $en), (Locale::Fr, $fr), (Locale::De, $de)],
        }
    };
}

pub const TEMPLATES: &[Template] = &[
    // nominative: plural only, the singular is the dictionary form shown
    t!("nom.these", "Э́то мои́ ", ".", Nominative.predicate, &[(&words::THINGS, PLURAL), (&words::CLOTHES, PLURAL), (&words::PAPERS, PLURAL), (&words::CLOSE, PLURAL)],
       en: "These are my {}.", fr: "Ce sont mes {}.", de: "Das sind meine {:nom}."),
    t!("nom.where", "Где ", "?", Nominative.subject, &[(&words::THINGS, PLURAL), (&words::CLOTHES, PLURAL), (&words::PAPERS, PLURAL), (&words::PEOPLE, PLURAL), (&words::VISITORS, PLURAL)],
       en: "Where are {the}?", fr: "Où sont {le} ?", de: "Wo sind {der:nom}?"),
    t!("nom.all", "Все ", " здесь.", Nominative.subject, &[(&words::PEOPLE, PLURAL), (&words::VISITORS, PLURAL), (&words::PAPERS, PLURAL), (&words::THINGS, PLURAL)],
       en: "All {the} are here.", fr: "{le} sont ici, sans exception.", de: "Alle {:nom} sind hier."),
    t!("nom.live", "Здесь живу́т ", ".", Nominative.subject, &[(&words::PEOPLE, PLURAL), (&words::ANIMALS, PLURAL)],
       en: "{} live here.", fr: "Ici vivent {un}.", de: "Hier wohnen {:nom}."),
    t!("nom.table", "На столе́ лежа́т ", ".", Nominative.subject, &[(&words::FRUIT, PLURAL), (&words::PAPERS, PLURAL)],
       en: "There are {} on the table.", fr: "Il y a {un} sur la table.", de: "Auf dem Tisch liegen {:nom}."),
    // genitive
    t!("gen.none", "У меня́ нет ", ".", Genitive.absence, &[(&words::THINGS, BOTH), (&words::PAPERS, BOTH), (&words::CLOTHES, BOTH), (&words::CLOSE_ONES, SINGULAR)],
       en: "I don’t have {a}.", fr: "Je n’ai pas {de}.", de: "Ich habe {kein:acc}."),
    t!("gen.wasnt", "Ра́ньше здесь не́ было ", ".", Genitive.absence, &[(&words::LANDMARKS, SINGULAR), (&words::WATERS, SINGULAR)],
       en: "There used to be no {} here.", fr: "Avant, il n’y avait pas {de} ici.", de: "Früher gab es hier {kein:acc}."),
    t!("gen.afraid", "Я бою́сь ", ".", Genitive.verbs, &[(&words::FEARS, BOTH)],
       en: "I am afraid of {the}.", fr: "J’ai peur {de le}.", de: "Ich habe Angst vor {der:dat}."),
    t!("gen.dread", "Он бои́тся ", ".", Genitive.verbs, &[(&words::DREADS, BOTH)],
       en: "He is afraid of {}.", fr: "Il a peur {de le}.", de: "Er hat Angst vor {der:dat}."),
    t!("gen.wish", "Жела́ю вам ", "!", Genitive.verbs, &[(&words::WISHES, BOTH)],
       en: "I wish you {}!", fr: "Je vous souhaite {de le} !", de: "Ich wünsche Ihnen {:acc}!"),
    t!("gen.without", "Я не могу́ жить без ", ".", Genitive.prepositions, &[(&words::NEEDS, BOTH)],
       en: "I can’t live without {}.", fr: "Je ne peux pas vivre sans {}.", de: "Ich kann nicht ohne {:acc} leben."),
    t!("gen.without_a", "Сейча́с тру́дно жить без ", ".", Genitive.prepositions, &[(&words::DEVICES, BOTH)],
       en: "It’s hard to live without {a} these days.", fr: "De nos jours, il est difficile de vivre sans {}.", de: "Heutzutage ist es schwer, ohne {:acc} zu leben."),
    t!("gen.without_the", "Она́ не мо́жет жить без ", ".", Genitive.prepositions, &[(&words::ESSENTIALS, BOTH)],
       en: "She can’t live without {the}.", fr: "Elle ne peut pas vivre sans {le}.", de: "Sie kann nicht ohne {der:acc} leben."),
    t!("gen.near", "Мы сиди́м о́коло ", ".", Genitive.prepositions, &[(&words::LANDMARKS, BOTH), (&words::WATERS, SINGULAR)],
       en: "We are sitting near {the}.", fr: "Nous sommes assis près {de le}.", de: "Wir sitzen neben {der:dat}."),
    t!("gen.from", "Мы идём из ", ".", Genitive.prepositions, &[(&words::PLACES, BOTH)],
       en: "We are coming from {the}.", fr: "Nous venons {de le}.", de: "Wir kommen gerade aus {der:dat}."),
    t!("gen.after", "По́сле ", " мы пойдём домо́й.", Genitive.prepositions, &[(&words::EVENTS, BOTH)],
       en: "After {the} we’ll go home.", fr: "Après {le}, nous rentrerons à la maison.", de: "Nach {der:dat} gehen wir nach Hause."),
    t!("gen.upto", "До ", " пять мину́т пешко́м.", Genitive.prepositions, &[(&words::PLACES, BOTH), (&words::SPOTS, BOTH)],
       en: "It’s a five-minute walk to {the}.", fr: "{le} est à cinq minutes à pied.", de: "Bis {zu der:dat} sind es fünf Minuten zu Fuß."),
    t!("gen.for", "Э́то пода́рок для ", ".", Genitive.prepositions, &[(&words::CLOSE, BOTH)],
       en: "This is a present for {my}.", fr: "C’est un cadeau pour {my}.", de: "Das ist ein Geschenk für {my:acc}."),
    t!("gen.house", "Э́то дом ", ".", Genitive.possession, &[(&words::PEOPLE, SINGULAR)],
       en: "This house belongs to {the}.", fr: "Cette maison appartient {à le}.", de: "Dieses Haus gehört {der:dat}."),
    t!("gen.photo", "Э́то фотогра́фия ", ".", Genitive.possession, &[(&words::CLOSE, BOTH)],
       en: "This is a photo of {my}.", fr: "C’est une photo de {my}.", de: "Das ist ein Foto von {my:dat}."),
    t!("gen.many", "Здесь мно́го ", ".", Genitive.quantity, &[(&words::PEOPLE, PLURAL), (&words::VISITORS, PLURAL), (&words::ANIMALS, PLURAL), (&words::LANDMARKS, PLURAL), (&words::FURNITURE, PLURAL)],
       en: "There are many {} here.", fr: "Il y a beaucoup {de} ici.", de: "Hier gibt es viele {:acc}."),
    t!("gen.five", "У нас пять ", ".", Genitive.quantity, &[(&words::PETS, PLURAL), (&words::THINGS, PLURAL), (&words::FRUIT, PLURAL)],
       en: "We have five {}.", fr: "Nous avons cinq {}.", de: "Wir haben fünf {:acc}."),
    t!("gen.kilo", "Купи́ килогра́мм ", ".", Genitive.quantity, &[(&words::FOODSTUFF, BOTH)],
       en: "Buy a kilo of {}.", fr: "Achète un kilo {de}.", de: "Kauf ein Kilo {:acc}."),
    t!("gen.glass", "Он вы́пил стака́н ", ".", Genitive.quantity, &[(&words::DRINKS, BOTH)],
       en: "He drank a glass of {}.", fr: "Il a bu un verre {de}.", de: "Er hat ein Glas {:acc} getrunken."),
    // dative
    t!("dat.towards", "Мы идём к ", ".", Dative.prepositions, &[(&words::PEOPLE, SINGULAR)],
       en: "We are going to see {the}.", fr: "Nous allons voir {le}.", de: "Wir gehen {zu der:dat}."),
    t!("dat.approach", "Мы подхо́дим к ", ".", Dative.prepositions, &[(&words::PLACES, BOTH), (&words::SPOTS, BOTH), (&words::LANDMARKS, SINGULAR), (&words::WATERS, SINGULAR)],
       en: "We are approaching {the}.", fr: "Nous approchons {de le}.", de: "Wir nähern uns {der:dat}."),
    t!("dat.along", "Мы гуля́ем по ", ".", Dative.prepositions, &[(&words::STROLLS, BOTH)],
       en: "We are walking through {the}.", fr: "Nous nous promenons dans {le}.", de: "Wir spazieren durch {der:acc}."),
    t!("dat.street", "Мы идём по ", ".", Dative.prepositions, &[(&words::STREETS, BOTH)],
       en: "We are walking along {the}.", fr: "Nous marchons le long {de le}.", de: "Wir gehen {der:acc} entlang."),
    t!("dat.miss", "Я скуча́ю по ", ".", Dative.prepositions, &[(&words::MISSED, BOTH)],
       en: "I miss {the}.", fr: "{le} me manque.", de: "Ich vermisse {der:acc}."),
    t!("dat.miss_my", "Я о́чень скуча́ю по ", ".", Dative.prepositions, &[(&words::CLOSE, SINGULAR)],
       en: "I miss {my} very much.", fr: "{my} me manque beaucoup.", de: "Ich vermisse {my:acc} sehr."),
    t!("dat.thanks", "Всё получи́лось благодаря́ ", ".", Dative.prepositions, &[(&words::HELPS, BOTH)],
       en: "It all worked out thanks to {the}.", fr: "Tout a réussi grâce {à le}.", de: "Alles hat dank {der:dat} geklappt."),
    t!("dat.call", "Я позвони́л ", ".", Dative.verbs, &[(&words::PEOPLE, BOTH), (&words::VISITORS, BOTH)],
       en: "I called {the}.", fr: "J’ai téléphoné {à le}.", de: "Ich habe {der:acc} angerufen."),
    t!("dat.call_my", "Я ча́сто звоню́ ", ".", Dative.verbs, &[(&words::CLOSE, BOTH)],
       en: "I often call {my}.", fr: "Je téléphone souvent à {my}.", de: "Ich rufe {my:acc} oft an."),
    t!("dat.help", "Я помога́ю ", ".", Dative.verbs, &[(&words::PEOPLE, BOTH), (&words::VISITORS, BOTH)],
       en: "I help {the}.", fr: "J’aide {le}.", de: "Ich helfe {der:dat}."),
    t!("dat.give", "Я дал кни́гу ", ".", Dative.recipient, &[(&words::PEOPLE, BOTH), (&words::VISITORS, BOTH)],
       en: "I gave the book to {the}.", fr: "J’ai donné le livre {à le}.", de: "Ich habe {der:dat} das Buch gegeben."),
    t!("dat.letter", "Я пишу́ письмо́ ", ".", Dative.recipient, &[(&words::CLOSE, BOTH)],
       en: "I am writing a letter to {my}.", fr: "J’écris une lettre à {my}.", de: "Ich schreibe {my:dat} einen Brief."),
    // accusative
    t!("acc.see", "Я ви́жу ", ".", Accusative.object, &[(&words::PEOPLE, BOTH), (&words::VISITORS, BOTH), (&words::ANIMALS, BOTH), (&words::LANDMARKS, BOTH), (&words::SIGHTS, BOTH)],
       en: "I see {the}.", fr: "Je vois {le}.", de: "Ich sehe {der:acc}."),
    t!("acc.love", "Я люблю́ ", ".", Accusative.object, &[(&words::LIKED, BOTH)],
       en: "I love {}.", fr: "J’aime {le}.", de: "Ich liebe {der:acc}."),
    t!("acc.like", "Она́ о́чень лю́бит ", ".", Accusative.object, &[(&words::FAVOURITES, BOTH)],
       en: "She really loves {}.", fr: "Elle adore {le}.", de: "Sie mag {:acc} sehr."),
    t!("acc.wait", "Мы ждём ", ".", Accusative.object, &[(&words::AWAITED, BOTH)],
       en: "We are waiting for {the}.", fr: "Nous attendons {le}.", de: "Wir warten auf {der:acc}."),
    t!("acc.draw", "Он рису́ет ", ".", Accusative.object, &[(&words::DRAWN, BOTH)],
       en: "He is drawing {a}.", fr: "Il dessine {un}.", de: "Er zeichnet {ein:acc}."),
    t!("acc.buy", "Она́ купи́ла ", ".", Accusative.object, &[(&words::THINGS, BOTH), (&words::CLOTHES, BOTH), (&words::FRUIT, BOTH)],
       en: "She bought {a}.", fr: "Elle a acheté {un}.", de: "Sie hat {ein:acc} gekauft."),
    t!("acc.search", "Я ищу́ ", ".", Accusative.object, &[(&words::THINGS, BOTH), (&words::PAPERS, BOTH), (&words::CLOTHES, BOTH)],
       en: "I am looking for {the}.", fr: "Je cherche {le}.", de: "Ich suche {der:acc}."),
    t!("acc.eat", "Мы еди́м ", ".", Accusative.object, &[(&words::DISHES, BOTH), (&words::FRUIT, BOTH)],
       en: "We are eating {the}.", fr: "Nous mangeons {le}.", de: "Wir essen {der:acc}."),
    t!("acc.drink", "Он пьёт ", ".", Accusative.object, &[(&words::DRINKS, BOTH)],
       en: "He is drinking {the}.", fr: "Il boit {le}.", de: "Er trinkt {der:acc}."),
    t!("acc.to", "Мы идём в ", ".", Accusative.direction, &[(&words::PLACES, BOTH)],
       en: "We are going to {the}.", fr: "Nous allons {à le}.", de: "Wir gehen {in der:acc}."),
    t!("acc.onto", "Мы идём на ", ".", Accusative.direction, &[(&words::SPOTS, BOTH), (&words::EVENTS, BOTH)],
       en: "We are going to {the}.", fr: "Nous allons {à le}.", de: "Wir gehen {zu der:dat}."),
    t!("acc.tell", "Расскажи́ мне про ", ".", Accusative.prepositions, &[(&words::SUBJECTS, BOTH)],
       en: "Tell me about {the}.", fr: "Parle-moi {de le}.", de: "Erzähl mir etwas über {der:acc}."),
    t!("acc.thanks", "Спаси́бо за ", ".", Accusative.prepositions, &[(&words::FAVOURS, BOTH)],
       en: "Thank you for {the}.", fr: "Merci pour {le}.", de: "Danke für {der:acc}."),
    // instrumental
    t!("ins.proud", "Я горжу́сь ", ".", Instrumental.verbs, &[(&words::ACHIEVEMENTS, BOTH)],
       en: "I am proud of {the}.", fr: "Je suis fier {de le}.", de: "Ich bin stolz auf {der:acc}."),
    t!("ins.proud_my", "Я о́чень горжу́сь ", ".", Instrumental.verbs, &[(&words::CLOSE, BOTH)],
       en: "I am very proud of {my}.", fr: "Je suis très fier de {my}.", de: "Ich bin sehr stolz auf {my:acc}."),
    t!("ins.interested", "Он интересу́ется ", ".", Instrumental.verbs, &[(&words::THEMES, BOTH)],
       en: "He is interested in {}.", fr: "Il s’intéresse {à le}.", de: "Er interessiert sich für {:acc}."),
    t!("ins.admires", "Она́ любу́ется ", ".", Instrumental.verbs, &[(&words::SIGHTS, BOTH)],
       en: "She is admiring {the}.", fr: "Elle admire {le}.", de: "Sie bewundert {der:acc}."),
    t!("ins.talk", "Я говорю́ с ", ".", Instrumental.with, &[(&words::PEOPLE, BOTH), (&words::VISITORS, BOTH)],
       en: "I am talking with {the}.", fr: "Je parle avec {le}.", de: "Ich spreche mit {der:dat}."),
    t!("ins.live_my", "Я живу́ с ", ".", Instrumental.with, &[(&words::CLOSE, BOTH)],
       en: "I live with {my}.", fr: "J’habite avec {my}.", de: "Ich wohne mit {my:dat} zusammen."),
    t!("ins.met", "Я познако́мился с ", ".", Instrumental.with, &[(&words::PEOPLE, BOTH), (&words::VISITORS, BOTH)],
       en: "I got to know {the}.", fr: "J’ai fait la connaissance {de le}.", de: "Ich habe {der:acc} kennengelernt."),
    t!("ins.tea", "Я пью чай с ", ".", Instrumental.with, &[(&words::WITH_TEA, BOTH)],
       en: "I drink tea with {}.", fr: "Je bois du thé avec {de le}.", de: "Ich trinke Tee mit {:dat}."),
    t!("ins.write", "Он пи́шет ", ".", Instrumental.means, &[(&words::PENS, BOTH)],
       en: "He writes with {a}.", fr: "Il écrit avec {un}.", de: "Er schreibt mit {ein:dat}."),
    t!("ins.become", "Он хо́чет стать ", ".", Instrumental.being, &[(&words::PROFESSIONS, SINGULAR)],
       en: "He wants to become {a}.", fr: "Il veut devenir {}.", de: "Er will {:nom} werden."),
    t!("ins.become_all", "Они́ хотя́т стать ", ".", Instrumental.being, &[(&words::PROFESSIONS, PLURAL)],
       en: "They want to become {}.", fr: "Ils veulent devenir {}.", de: "Sie wollen {:nom} werden."),
    t!("ins.works", "Она́ рабо́тает ", ".", Instrumental.being, &[(&words::WOMENS_PROFESSIONS, BOTH)],
       en: "She works as {a}.", fr: "Elle travaille comme {}.", de: "Sie arbeitet als {:nom}."),
    t!("ins.under", "Ко́шка спит под ", ".", Instrumental.location, &[(&words::FURNITURE, SINGULAR)],
       en: "The cat is sleeping under {the}.", fr: "Le chat dort sous {le}.", de: "Die Katze schläft unter {der:dat}."),
    t!("ins.behind", "Мы стои́м за ", ".", Instrumental.location, &[(&words::LANDMARKS, SINGULAR)],
       en: "We are standing behind {the}.", fr: "Nous sommes derrière {le}.", de: "Wir stehen hinter {der:dat}."),
    t!("ins.before", "Такси́ стои́т пе́ред ", ".", Instrumental.location, &[(&words::PLACES_FRONT, BOTH)],
       en: "The taxi is in front of {the}.", fr: "Le taxi est devant {le}.", de: "Das Taxi steht vor {der:dat}."),
    // prepositional (о becomes об before a vowel: Template::before_for)
    t!("prep.think", "Я ду́маю о ", ".", Prepositional.about, &[(&words::SUBJECTS, BOTH)],
       en: "I am thinking about {the}.", fr: "Je pense {à le}.", de: "Ich denke an {der:acc}."),
    t!("prep.think_my", "Я ча́сто ду́маю о ", ".", Prepositional.about, &[(&words::CLOSE, BOTH)],
       en: "I often think about {my}.", fr: "Je pense souvent à {my}.", de: "Ich denke oft an {my:acc}."),
    t!("prep.talk", "Мы говори́м о ", ".", Prepositional.about, &[(&words::THEMES, BOTH)],
       en: "We are talking about {}.", fr: "Nous parlons {de le}.", de: "Wir sprechen über {:acc}."),
    t!("prep.dream", "Она́ мечта́ет о ", ".", Prepositional.about, &[(&words::DREAMS, BOTH)],
       en: "She dreams of {a}.", fr: "Elle rêve d’{un}.", de: "Sie träumt von {ein:dat}."),
    t!("prep.book", "Э́то кни́га о ", ".", Prepositional.about, &[(&words::BOOK_THEMES, BOTH)],
       en: "This is a book about {}.", fr: "C’est un livre sur {le}.", de: "Das ist ein Buch über {:acc}."),
    t!("prep.forgot", "Я забы́л о ", ".", Prepositional.about, &[(&words::APPOINTMENTS, BOTH)],
       en: "I forgot about {the}.", fr: "J’ai oublié {le}.", de: "Ich habe {der:acc} vergessen."),
    t!("prep.in", "Мы бы́ли в ", ".", Prepositional.location, &[(&words::PLACES, BOTH), (&words::ROOMS, BOTH)],
       en: "We were in {the}.", fr: "Nous étions dans {le}.", de: "Wir waren {in der:dat}."),
    t!("prep.event", "Мы бы́ли на ", ".", Prepositional.location, &[(&words::EVENTS, BOTH)],
       en: "We were at {the}.", fr: "Nous étions {à le}.", de: "Wir waren {bei der:dat}."),
    t!("prep.meet", "Мы встре́тились на ", ".", Prepositional.location, &[(&words::SPOTS, BOTH)],
       en: "We met at {the}.", fr: "Nous nous sommes retrouvés {à le}.", de: "Wir haben uns {an der:dat} getroffen."),
    t!("prep.travel", "Мы путеше́ствуем на ", ".", Prepositional.transport, &[(&words::VEHICLES, BOTH)],
       en: "We are travelling by {}.", fr: "Nous voyageons en {}.", de: "Wir reisen mit {der:dat}."),
];

/// The use ids of each case, as in `USES` in `frontend/src/shared/grammar/cases.ts`.
/// A template's `reason` must be one of its case's.
pub fn reasons(case: Case) -> &'static [&'static str] {
    match case {
        Case::Nominative => &["subject", "predicate", "dictionary"],
        Case::Genitive => &["possession", "absence", "quantity", "prepositions", "verbs"],
        Case::Dative => &["recipient", "impersonal", "prepositions", "verbs"],
        Case::Accusative => &["object", "direction", "time", "prepositions"],
        Case::Instrumental => &["means", "with", "location", "being", "verbs", "time"],
        Case::Prepositional => &["location", "about", "transport", "time"],
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;
    use crate::grammar::Gender;

    #[test]
    fn every_case_has_frames() {
        for case in Case::ALL {
            let count = TEMPLATES.iter().filter(|t| t.case == *case).count();
            assert!(count >= 4, "{case}: {count}");
        }
    }

    #[test]
    fn frames_are_well_formed() {
        let mut ids = HashSet::new();
        for t in TEMPLATES {
            assert!(ids.insert(t.id), "duplicate {}", t.id);
            assert!(
                reasons(t.case).contains(&t.reason),
                "{}: {}",
                t.id,
                t.reason
            );
            assert!(
                !t.before.trim().is_empty() || !t.after.trim().is_empty(),
                "{}",
                t.id
            );
            assert!(t.before.is_empty() || t.before.ends_with(' '), "{}", t.id);
            assert!(t.after.chars().all(|c| !c.is_alphabetic()) || t.after.starts_with(' '));
            for (locale, text) in t.translations {
                assert_eq!(text.matches('{').count(), 1, "{}: {text}", t.id);
                assert_eq!(text.matches('}').count(), 1, "{}: {text}", t.id);
                let (_, slot, _) = t.split(locale).unwrap();
                assert!(NounSlot::parse(locale, slot).is_some(), "{}: {text}", t.id);
            }
        }
    }

    #[test]
    fn every_frame_takes_nouns() {
        for t in TEMPLATES {
            let count: usize = Number::ALL.iter().map(|n| t.words_in(*n).count()).sum();
            assert!(count >= 3, "{}: {count}", t.id);
        }
        let frame = |id: &str| TEMPLATES.iter().find(|t| t.id == id).unwrap();
        assert!(frame("acc.wait").takes("поезд", Number::Singular));
        assert!(!frame("acc.wait").takes("поезд", Number::Plural));
        assert!(!frame("acc.wait").takes("тень", Number::Plural));
        // The nominative singular is the dictionary form: it gives itself away.
        for t in TEMPLATES.iter().filter(|t| t.case == Case::Nominative) {
            assert_eq!(t.words_in(Number::Singular).count(), 0, "{}", t.id);
        }
    }

    #[test]
    fn s_becomes_so_before_some_clusters() {
        let talk = TEMPLATES.iter().find(|t| t.id == "ins.talk").unwrap();
        assert_eq!(talk.before_for("студе́нтом"), "Я говорю́ со ");
        assert_eq!(talk.before_for("шко́льницей"), "Я говорю́ со ");
        assert_eq!(talk.before_for("сосе́дом"), "Я говорю́ с ");
        assert_eq!(talk.before_for("врачо́м"), "Я говорю́ с ");
    }

    #[test]
    fn stress_is_marked_on_words_of_several_syllables() {
        // Unstressed after a stressed не́: не́ было.
        const CLITICS: &[&str] = &["было"];
        for t in TEMPLATES {
            let text = format!("{}{}", t.before, t.after);
            for word in text.split(|c: char| !c.is_alphabetic() && c != '\u{301}') {
                let vowels = word
                    .chars()
                    .filter(|c| "аэыуояеёюиАЭЫУОЯЕЁЮИ".contains(*c))
                    .count();
                let marked = word.contains('\u{301}') || word.contains(['ё', 'Ё']);
                assert!(
                    vowels <= 1 || marked || CLITICS.contains(&word),
                    "{}: {word}",
                    t.id
                );
            }
        }
    }

    #[test]
    fn translations_get_the_noun_with_its_article() {
        let frame = |id: &str| TEMPLATES.iter().find(|t| t.id == id).unwrap();
        let sentence = |id: &str, noun: &NounForms, number| {
            let t = frame(id);
            t.frame(noun.locale)
                .unwrap()
                .replace("___", &t.noun_phrase(noun, number).unwrap())
        };
        let forms = |locale, singular: &str, plural: &str, gender| NounForms {
            locale,
            singular: singular.into(),
            plural: Some(plural.into()),
            gender,
            plural_only: false,
            oblique: None,
        };
        let dog = NounForms::from_meaning(Locale::En, "dog; hound").unwrap();
        let chien = forms(Locale::Fr, "chien", "chiens", Some(Gender::Masculine));
        let hund = forms(Locale::De, "Hund", "Hunde", Some(Gender::Masculine));
        use Number::*;
        assert_eq!(sentence("dat.call", &dog, Singular), "I called the dog.");
        assert_eq!(
            sentence("dat.call", &chien, Singular),
            "J’ai téléphoné au chien."
        );
        assert_eq!(
            sentence("dat.call", &hund, Singular),
            "Ich habe den Hund angerufen."
        );
        assert_eq!(sentence("dat.help", &hund, Plural), "Ich helfe den Hunden.");
        assert_eq!(sentence("gen.five", &dog, Plural), "We have five dogs.");
        assert_eq!(
            sentence("gen.none", &chien, Singular),
            "Je n’ai pas de chien."
        );
        assert_eq!(
            sentence("dat.towards", &hund, Singular),
            "Wir gehen zum Hund."
        );
        // At the start of the sentence.
        assert_eq!(sentence("nom.live", &dog, Plural), "Dogs live here.");
        assert_eq!(
            sentence("nom.all", &chien, Plural),
            "Les chiens sont ici, sans exception."
        );
        // No German frame in Russian.
        assert_eq!(frame("dat.call").frame(Locale::Ru), None);
    }

    #[test]
    fn o_becomes_ob_before_a_vowel() {
        let think = TEMPLATES.iter().find(|t| t.id == "prep.think").unwrap();
        assert_eq!(think.before_for("окне́"), "Я ду́маю об ");
        assert_eq!(think.before_for("кни́ге"), "Я ду́маю о ");
        assert_eq!(think.before_for("ёжике"), "Я ду́маю о "); // о ёжике
        let see = TEMPLATES.iter().find(|t| t.id == "acc.see").unwrap();
        assert_eq!(see.before_for("окно́"), "Я ви́жу ");
    }
}
