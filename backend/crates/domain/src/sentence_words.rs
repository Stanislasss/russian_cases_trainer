//! Which nouns make sense in which sentence frames. A noun picked at random
//! makes sentences like "we are waiting for the shadow", so every frame in
//! [`crate::sentences`] names the groups of nouns it takes, and only the nouns
//! listed here come up in the sentence game.
//!
//! When adding a noun: it has to be in the word list (spelled as there, ё
//! included), and its first meaning in each language has to be the one meant
//! here, as that's what the translated sentence says. Nouns with -у́ after в/на
//! (в лесу́) don't belong in [`PLACES`], [`ROOMS`] and [`SPOTS`].

use crate::grammar::{Gender, Locale, Number};
use crate::noun_phrase::NounForms;

/// A group of nouns that fit the same frames, separated by spaces.
#[derive(Debug, PartialEq, Eq)]
pub struct Words {
    /// Used in the singular and in the plural.
    pub both: &'static str,
    /// Only the singular makes sense (молоко́, му́зыка, ма́ма).
    pub singular: &'static str,
    /// Only the plural does (де́ньги, перча́тки).
    pub plural: &'static str,
}

impl Words {
    /// The dictionary forms of the nouns usable in `number`.
    pub fn in_number(&self, number: Number) -> impl Iterator<Item = &'static str> {
        let only = match number {
            Number::Singular => self.singular,
            Number::Plural => self.plural,
        };
        self.both.split_whitespace().chain(only.split_whitespace())
    }
}

/// Family and others one has: "my brother", "my neighbour".
pub const CLOSE: Words = Words {
    both: "брат сестра сын дочь дядя тётя дедушка бабушка внук внучка друг подруга сосед соседка \
           коллега приятель начальник племянник племянница учитель учительница",
    singular: "мама папа отец мать муж жена невеста жених",
    plural: "родитель",
};

/// People one can meet, call, help.
pub const PEOPLE: Words = Words {
    both: "врач доктор учитель учительница студент студентка школьник школьница ученик ученица \
           девушка мальчик девочка старик старушка директор официант официантка продавец \
           водитель журналист журналистка писатель поэт художник художница артист актёр актриса \
           певец певица музыкант инженер профессор преподаватель переводчик редактор секретарь \
           адвокат судья солдат офицер капитан лётчик пилот моряк матрос повар парикмахер хирург \
           медсестра психолог спортсмен футболист тренер турист иностранец милиционер рыбак охотник фермер строитель архитектор \
           министр программист историк философ юрист бухгалтер механик балерина \
           режиссёр композитор монах священник женщина мужчина",
    singular: "президент король королева принц принцесса",
    plural: "",
};

/// People in passing: one helps and sees them, but "the reader's house" is odd.
pub const VISITORS: Words = Words {
    both: "гость клиент покупатель пациент пассажир читатель зритель",
    singular: "",
    plural: "",
};

/// What a man can be or become by profession.
pub const PROFESSIONS: Words = Words {
    both: "врач учитель журналист писатель поэт художник артист актёр певец музыкант инженер \
           профессор преподаватель переводчик адвокат офицер лётчик пилот моряк повар парикмахер \
           хирург психолог спортсмен футболист тренер фермер строитель архитектор программист \
           историк философ юрист бухгалтер механик режиссёр композитор священник рыбак",
    singular: "президент министр",
    plural: "",
};

pub const WOMENS_PROFESSIONS: Words = Words {
    both: "",
    singular: "учительница медсестра певица актриса журналистка официантка художница балерина \
               секретарша переводчица продавщица",
    plural: "",
};

pub const ANIMALS: Words = Words {
    both: "собака кошка кот лошадь корова коза овца свинья кролик заяц волк лиса медведь \
           тигр слон обезьяна верблюд олень мышь крыса черепаха змея лягушка птица попугай \
           воробей голубь ворона сова гусь курица петух лебедь рыба дельфин кит пингвин \
           крокодил паук бык осёл",
    singular: "",
    plural: "пчела муха комар бабочка",
};

/// Animals one keeps: "we have five cats", not "five bears".
pub const PETS: Words = Words {
    both: "собака кошка кот лошадь корова коза овца свинья кролик черепаха попугай гусь курица петух",
    singular: "",
    plural: "",
};

/// Animals to be afraid of.
pub const FEARS: Words = Words {
    both: "собака змея паук крыса мышь волк медведь экзамен врач начальник директор учитель лошадь крокодил",
    singular: "",
    plural: "пчела",
};

/// Countable food.
pub const FRUIT: Words = Words {
    both: "яблоко груша банан апельсин лимон помидор огурец персик арбуз дыня орех гриб",
    singular: "",
    plural: "ягода",
};

pub const DISHES: Words = Words {
    both: "пирог торт салат бутерброд котлета сосиска конфета яйцо булочка блин",
    singular: "суп каша хлеб сыр мясо рыба рис шоколад капуста колбаса картошка",
    plural: "",
};

/// Food one buys by weight.
pub const FOODSTUFF: Words = Words {
    both: "",
    singular: "сахар рис мясо сыр колбаса картошка капуста соль рыба шоколад",
    plural: "яблоко груша банан апельсин лимон помидор огурец персик орех гриб конфета сосиска",
};

pub const DRINKS: Words = Words {
    both: "",
    singular: "вода молоко чай сок пиво вино водка коньяк лимонад ",
    plural: "",
};

/// What goes into tea or comes with it.
pub const WITH_TEA: Words = Words {
    both: "",
    singular: "молоко сахар мёд лимон варенье печенье торт пирог",
    plural: "конфета",
};

/// What one can like as such: "I love music".
pub const LIKED: Words = Words {
    both: "",
    singular: "музыка театр спорт футбол литература искусство природа история математика поэзия живопись зима лето осень весна",
    plural: "",
};

/// Things one owns, buys, looks for or gives.
pub const THINGS: Words = Words {
    both: "книга телефон компьютер картина сумка чемодан рюкзак зонтик словарь учебник тетрадь \
           ручка карандаш блокнот открытка игрушка кукла мяч чашка тарелка ложка вилка нож стакан \
           бутылка коробка лампа фотоаппарат гитара фонарь кольцо браслет зеркало подушка одеяло \
           полотенце кошелёк ваза чайник молоток топор верёвка велосипед свеча цветок \
           телевизор холодильник карта",
    singular: "",
    plural: "",
};

/// Papers and the like one has or hasn't on one.
pub const PAPERS: Words = Words {
    both: "билет паспорт документ ключ письмо фотография газета журнал виза",
    singular: "",
    plural: "",
};

pub const CLOTHES: Words = Words {
    both: "рубашка платье куртка шапка шляпа костюм пиджак юбка футболка плащ шуба \
           шарф платок галстук ремень",
    singular: "",
    plural: "перчатка ботинок сапог туфля носок брюки шорты штаны",
};

/// Large things: a cat sleeps under them, one stands or sits by them.
pub const FURNITURE: Words = Words {
    both: "стол диван кровать стул кресло скамейка дерево машина автомобиль куст лестница",
    singular: "",
    plural: "",
};

/// Outdoors or indoors, what people stand behind or next to.
pub const LANDMARKS: Words = Words {
    both: "дом дерево машина автобус забор памятник палатка грузовик киоск фонтан",
    singular: "дверь стена школа театр музей вокзал церковь гостиница ресторан магазин больница",
    plural: "",
};

/// One sits by them, but doesn't stand behind them: за реко́й is "across the river".
pub const WATERS: Words = Words {
    both: "",
    singular: "озеро река",
    plural: "",
};

/// Buildings with people in them: в + prepositional (where) or accusative (where to).
pub const PLACES: Words = Words {
    both: "",
    singular: "школа университет институт музей театр ресторан гостиница больница аптека \
               библиотека магазин банк церковь парк город деревня кинотеатр зоопарк цирк клуб \
               отель монастырь бассейн поликлиника супермаркет посольство собор \
               лаборатория ",
    plural: "",
};

/// Only where: one doesn't say "we are going to the apartment".
pub const ROOMS: Words = Words {
    both: "",
    singular: "комната квартира кухня спальня кабинет гараж подвал лифт лагерь пещера коридор \
               палатка машина",
    plural: "",
};

/// на + prepositional (where) or accusative (where to).
pub const SPOTS: Words = Words {
    both: "",
    singular: "вокзал рынок стадион завод фабрика почта станция пляж остановка",
    plural: "",
};

/// Events: на + prepositional or accusative, after them one goes home.
pub const EVENTS: Words = Words {
    both: "",
    singular: "концерт лекция урок экзамен выставка собрание свадьба конференция матч спектакль \
               фестиваль ",
    plural: "",
};

/// What one strolls through.
pub const STROLLS: Words = Words {
    both: "",
    singular: "парк город деревня музей рынок сад лес зоопарк центр",
    plural: "",
};

/// What one walks along.
pub const STREETS: Words = Words {
    both: "",
    singular: "улица дорога берег коридор тропинка аллея",
    plural: "",
};

pub const VEHICLES: Words = Words {
    both: "",
    singular: "автобус поезд трамвай машина самолёт корабль велосипед мотоцикл пароход лодка \
               автомобиль грузовик ",
    plural: "",
};

/// What comes. Not ответ, лето, обед, каникулы and the like: those one waits for
/// in the genitive too (ждём ле́та), so the accusative wouldn't be the only answer.
pub const AWAITED: Words = Words {
    both: "гость",
    singular: "автобус поезд трамвай самолёт корабль машина врач медсестра учитель учительница \
               директор водитель официант официантка",
    plural: "",
};

/// What one thanks for.
pub const FAVOURS: Words = Words {
    both: "подарок совет письмо цветок книга открытка вопрос приглашение идея билет фотография",
    singular: "помощь ужин обед завтрак поддержка урок ответ чай информация вечер",
    plural: "",
};

/// Countable things to talk, read and think about.
pub const SUBJECTS: Words = Words {
    both: "фильм книга роман проблема план проект ошибка праздник путешествие встреча поездка \
           экзамен город страна школа картина сказка песня спектакль концерт ресторан музей",
    singular: "война революция погода будущее",
    plural: "выборы каникулы",
};

/// Uncountable ones: "a book about love", "interested in music".
pub const THEMES: Words = Words {
    both: "",
    singular: "музыка история политика спорт наука искусство литература природа религия \
               философия экономика культура космос театр футбол живопись архитектура психология \
               техника математика физика химия биология география медицина поэзия",
    plural: "",
};

/// Themes of books only.
pub const BOOK_THEMES: Words = Words {
    both: "",
    singular: "дружба война смерть счастье свобода природа музыка искусство спорт театр \
               футбол религия политика здоровье",
    plural: "собака кошка лошадь птица динозавр слон волк",
};

/// Dreams of: "a holiday", "a dog".
pub const DREAMS: Words = Words {
    both: "",
    singular: "отпуск путешествие машина дом собака кошка дача квартира велосипед поездка \
               карьера лошадь свадьба",
    plural: "",
};

pub const SIGHTS: Words = Words {
    both: "картина цветок озеро звезда гора роза церковь корабль",
    singular: "закат рассвет пейзаж море небо город луна река сад собор парк \
               радуга вид площадь",
    plural: "",
};

pub const DRAWN: Words = Words {
    both: "дом дерево цветок машина корабль собака кошка лошадь птица рыба слон самолёт \
           поезд роза",
    singular: "",
    plural: "",
};

/// What one wishes others.
pub const WISHES: Words = Words {
    both: "",
    singular: "счастье здоровье удача успех радость терпение",
    plural: "",
};

pub const ACHIEVEMENTS: Words = Words {
    both: "победа успех",
    singular: "команда работа результат страна школа университет",
    plural: "",
};

/// What one can't live without.
pub const NEEDS: Words = Words {
    both: "",
    singular: "музыка работа чай шоколад футбол спорт свобода молоко сахар",
    plural: "книга цветок",
};

/// The same, countable: "without a phone".
pub const DEVICES: Words = Words {
    both: "",
    singular: "телефон компьютер машина телевизор холодильник велосипед",
    plural: "",
};

/// What one misses when away.
pub const MISSED: Words = Words {
    both: "",
    singular: "дом город деревня море школа лето солнце собака кошка университет театр \
               снег родина",
    plural: "",
};

/// What things work out thanks to.
pub const HELPS: Words = Words {
    both: "врач учитель адвокат инженер тренер переводчик",
    singular: "помощь опыт план поддержка погода интернет",
    plural: "совет",
};

/// What one forgets about.
pub const APPOINTMENTS: Words = Words {
    both: "встреча экзамен урок звонок билет письмо подарок обещание",
    singular: "ужин праздник собрание свидание свадьба",
    plural: "",
};

/// Tools to write with.
pub const PENS: Words = Words {
    both: "",
    singular: "ручка карандаш фломастер",
    plural: "",
};

/// What one fears in general: "afraid of death".
pub const DREADS: Words = Words {
    both: "",
    singular: "темнота высота смерть боль война гроза буря вода",
    plural: "",
};

/// Food and animals one loves.
pub const FAVOURITES: Words = Words {
    both: "",
    singular: "шоколад чай молоко рыба сыр мёд мясо рис",
    plural: "собака кошка лошадь птица яблоко груша банан апельсин цветок ягода конфета книга",
};

/// The same, of which there is one: "without the sea".
pub const ESSENTIALS: Words = Words {
    both: "",
    singular: "море солнце интернет театр",
    plural: "",
};

/// People and animals one has or hasn't got: "I don't have a brother".
pub const CLOSE_ONES: Words = Words {
    both: "",
    singular: "брат сестра дядя тётя дедушка бабушка друг подруга собака кошка",
    plural: "",
};

/// Buildings a taxi stops at.
pub const PLACES_FRONT: Words = Words {
    both: "",
    singular: "школа университет институт музей театр ресторан гостиница больница аптека \
               библиотека магазин банк церковь кинотеатр зоопарк цирк отель поликлиника \
               супермаркет посольство вокзал стадион завод почта дом",
    plural: "",
};

/// The translations of nouns whose first dictionary meaning is another one
/// (ру́чка: "main", маши́на: "machine") or lacks a gender or plural: English,
/// French, German. Empty where the dictionary's is fine. Written as
/// "f.voiture/voitures": gender, singular, plural (English plurals follow rules
/// unless given); "!" in front means plural only, "~" the weak form of a German noun.
pub const GLOSSES: &[(&str, &str, &str, &str)] = &[
    ("друг", "", "m.ami/amis", ""),
    ("приятель", "friend", "m.copain/copains", ""),
    ("начальник", "", "", "m.Chef/Chefs"),
    ("учитель", "", "m.enseignant/enseignants", ""),
    ("учительница", "", "f.enseignante/enseignantes", ""),
    ("мама", "mum", "", ""),
    ("невеста", "fiancée", "f.fiancée/fiancées", ""),
    ("жених", "fiancé", "", ""),
    ("жена", "", "f.femme/femmes", "f.Frau/Frauen"),
    ("родитель", "", "!m.parents", "!Eltern"),
    ("врач", "doctor", "m.médecin/médecins", ""),
    ("доктор", "doctor", "", ""),
    ("студентка", "student", "", ""),
    ("школьница", "", "f.écolière/écolières", ""),
    ("ученица", "", "f.élève/élèves", ""),
    ("девушка", "young woman", "f.jeune fille/jeunes filles", ""),
    ("девочка", "", "f.petite fille/petites filles", ""),
    ("старик", "", "m.vieillard/vieillards", "m.Greis/Greise"),
    (
        "старушка",
        "",
        "f.vieille dame/vieilles dames",
        "f.Seniorin/Seniorinnen",
    ),
    ("гость", "guest", "m.invité/invités", ""),
    ("продавец", "salesman", "m.vendeur/vendeurs", ""),
    (
        "журналистка",
        "journalist",
        "f.journaliste/journalistes",
        "",
    ),
    ("художник", "painter", "", "m.Maler/Maler"),
    (
        "художница",
        "painter",
        "f.peintre/peintres",
        "f.Malerin/Malerinnen",
    ),
    ("адвокат", "lawyer", "", ""),
    ("лётчик", "pilot", "", "m.Pilot/Piloten~Piloten"),
    ("пилот", "", "m.pilote/pilotes", ""),
    ("моряк", "sailor", "", ""),
    ("матрос", "sailor", "m.matelot/matelots", ""),
    ("спортсмен", "athlete", "", ""),
    ("футболист", "footballer", "", ""),
    ("тренер", "coach", "", ""),
    ("клиент", "customer", "m.client/clients", ""),
    ("покупатель", "customer", "", ""),
    ("пациент", "", "m.patient/patients", ""),
    ("зритель", "spectator", "", ""),
    (
        "милиционер",
        "",
        "m.policier/policiers",
        "m.Polizist/Polizisten~Polizisten",
    ),
    (
        "строитель",
        "",
        "m.ouvrier du bâtiment/ouvriers du bâtiment",
        "",
    ),
    ("министр", "minister", "", ""),
    ("программист", "", "m.programmeur/programmeurs", ""),
    ("философ", "", "m.philosophe/philosophes", ""),
    ("бухгалтер", "accountant", "", ""),
    ("механик", "mechanic", "", ""),
    ("балерина", "ballerina", "", "f.Ballerina/Ballerinen"),
    (
        "режиссёр",
        "film director",
        "m.réalisateur/réalisateurs",
        "",
    ),
    ("принцесса", "", "f.princesse/princesses", ""),
    ("секретарша", "", "f.secrétaire/secrétaires", ""),
    (
        "переводчица",
        "translator",
        "f.traductrice/traductrices",
        "f.Übersetzerin/Übersetzerinnen",
    ),
    ("продавщица", "shop assistant", "f.vendeuse/vendeuses", ""),
    ("кошка", "", "m.chat/chats", ""),
    ("лягушка", "frog", "", ""),
    ("голубь", "", "m.pigeon/pigeons", ""),
    ("петух", "rooster", "", ""),
    ("комар", "mosquito/mosquitoes", "", ""),
    ("экзамен", "exam", "", ""),
    ("темнота", "darkness", "", ""),
    ("высота", "!heights", "m.vide/vides", ""),
    ("смерть", "", "f.mort/morts", ""),
    ("гроза", "!thunderstorms", "m.orage/orages", ""),
    ("буря", "!storms", "f.tempête/tempêtes", ""),
    ("апельсин", "", "", "f.Orange/Orangen"),
    ("арбуз", "watermelon", "", ""),
    ("орех", "", "f.noix/noix", "f.Nuss/Nüsse"),
    ("пирог", "", "f.tarte/tartes", ""),
    (
        "бутерброд",
        "",
        "m.sandwich/sandwichs",
        "n.Sandwich/Sandwiches",
    ),
    ("котлета", "", "", "f.Frikadelle/Frikadellen"),
    ("конфета", "", "m.bonbon/bonbons", "n.Bonbon/Bonbons"),
    (
        "булочка",
        "bun",
        "m.petit pain/petits pains",
        "n.Brötchen/Brötchen",
    ),
    ("блин", "", "f.crêpe/crêpes", ""),
    ("суп", "", "f.soupe/soupes", ""),
    ("каша", "porridge", "", ""),
    ("мясо", "meat", "", ""),
    ("колбаса", "", "m.saucisson/saucissons", ""),
    ("картошка", "!potatoes", "!f.pommes de terre", "!Kartoffeln"),
    ("сок", "", "m.jus/jus", ""),
    ("водка", "", "f.vodka/vodkas", ""),
    ("варенье", "jam", "", "f.Marmelade/Marmeladen"),
    ("печенье", "!biscuits", "!m.biscuits", "!Kekse"),
    ("поэзия", "", "", "f.Poesie/Poesien"),
    ("театр", "theatre", "", ""),
    ("телефон", "phone", "", ""),
    ("картина", "painting", "m.tableau/tableaux", ""),
    (
        "ручка",
        "",
        "m.stylo/stylos",
        "m.Kugelschreiber/Kugelschreiber",
    ),
    ("тетрадь", "exercise book", "", ""),
    (
        "блокнот",
        "notepad",
        "m.carnet/carnets",
        "m.Notizblock/Notizblöcke",
    ),
    ("мяч", "", "m.ballon/ballons", ""),
    ("ложка", "", "f.cuillère/cuillères", ""),
    (
        "фотоаппарат",
        "",
        "m.appareil photo/appareils photo",
        "f.Kamera/Kameras",
    ),
    (
        "фонарь",
        "torch",
        "f.lampe de poche/lampes de poche",
        "f.Taschenlampe/Taschenlampen",
    ),
    ("кольцо", "", "f.bague/bagues", ""),
    ("зеркало", "mirror", "", ""),
    ("кошелёк", "", "m.porte-monnaie/porte-monnaie", ""),
    (
        "чайник",
        "kettle",
        "f.bouilloire/bouilloires",
        "m.Wasserkocher/Wasserkocher",
    ),
    ("топор", "", "f.hache/haches", ""),
    ("верёвка", "", "", "n.Seil/Seile"),
    ("велосипед", "bike", "m.vélo/vélos", ""),
    ("свеча", "", "f.bougie/bougies", ""),
    ("телевизор", "television", "", "m.Fernseher/Fernseher"),
    ("холодильник", "fridge", "", ""),
    ("билет", "", "", "n.Ticket/Tickets"),
    ("паспорт", "", "", "m.Reisepass/Reisepässe"),
    ("фотография", "photo", "f.photo/photos", ""),
    ("журнал", "magazine", "", ""),
    ("платье", "", "f.robe/robes", ""),
    ("костюм", "suit", "", ""),
    ("пиджак", "suit jacket", "f.veste/vestes", ""),
    ("футболка", "T-shirt", "", ""),
    (
        "плащ",
        "raincoat",
        "m.imperméable/imperméables",
        "m.Regenmantel/Regenmäntel",
    ),
    ("шарф", "", "f.écharpe/écharpes", ""),
    (
        "платок",
        "headscarf",
        "m.foulard/foulards",
        "n.Kopftuch/Kopftücher",
    ),
    ("ремень", "belt", "", ""),
    ("ботинок", "shoe", "", ""),
    ("брюки", "!trousers", "", ""),
    ("штаны", "!trousers", "", ""),
    ("шорты", "!shorts", "", "!Shorts"),
    ("диван", "", "m.canapé/canapés", ""),
    ("лестница", "staircase", "", ""),
    ("машина", "", "f.voiture/voitures", ""),
    ("автомобиль", "", "f.voiture/voitures", ""),
    ("автобус", "", "m.bus/bus", ""),
    ("памятник", "", "", "n.Denkmal/Denkmäler"),
    ("вокзал", "station", "", ""),
    ("река", "", "f.rivière/rivières", ""),
    ("институт", "", "", "n.Institut/Institute"),
    ("город", "city", "f.ville/villes", ""),
    ("кинотеатр", "", "", "n.Kino/Kinos"),
    ("зоопарк", "zoo", "", ""),
    ("клуб", "", "m.club/clubs", ""),
    ("монастырь", "monastery", "", ""),
    ("бассейн", "swimming pool", "f.piscine/piscines", ""),
    ("поликлиника", "clinic", "f.clinique/cliniques", ""),
    ("квартира", "", "m.appartement/appartements", ""),
    ("кабинет", "", "m.bureau/bureaux", "n.Büro/Büros"),
    ("подвал", "", "f.cave/caves", ""),
    ("завод", "", "", "f.Fabrik/Fabriken"),
    ("фабрика", "", "f.usine/usines", ""),
    ("почта", "post office", "", "f.Post/Post"),
    ("станция", "", "f.station/stations", ""),
    ("остановка", "bus stop", "m.arrêt de bus/arrêts de bus", ""),
    ("площадь", "square", "f.place/places", ""),
    ("лекция", "", "f.conférence/conférences", ""),
    ("урок", "", "m.cours/cours", "m.Unterricht/Unterricht"),
    ("матч", "", "m.match/matchs", ""),
    ("фестиваль", "", "m.festival/festivals", ""),
    ("дорога", "", "f.route/routes", ""),
    ("берег", "shore", "m.rivage/rivages", ""),
    ("коридор", "", "", "m.Flur/Flure"),
    ("тропинка", "", "m.sentier/sentiers", ""),
    ("лес", "forest", "", ""),
    ("центр", "centre", "", "n.Zentrum/Zentren"),
    ("самолёт", "plane", "", ""),
    ("корабль", "", "m.bateau/bateaux", ""),
    ("мотоцикл", "motorbike", "", ""),
    ("пароход", "steamship", "", ""),
    ("праздник", "", "f.fête/fêtes", ""),
    ("ужин", "dinner", "", ""),
    ("выборы", "!elections", "!f.élections", "!Wahlen"),
    ("каникулы", "!holidays", "!f.vacances", "!Ferien"),
    ("совет", "tip", "", "m.Ratschlag/Ratschläge"),
    ("приглашение", "", "f.invitation/invitations", ""),
    ("поддержка", "support", "m.soutien/soutiens", ""),
    ("фильм", "film", "", ""),
    ("план", "", "m.plan/plans", ""),
    ("ошибка", "", "f.erreur/erreurs", ""),
    ("путешествие", "", "m.voyage/voyages", ""),
    ("поездка", "trip", "m.voyage/voyages", ""),
    ("погода", "", "f.météo/météos", ""),
    ("сказка", "fairy tale", "", ""),
    ("экономика", "economics", "", ""),
    ("космос", "", "m.espace/espaces", "f.Raumfahrt/Raumfahrt"),
    ("техника", "technology", "f.technologie/technologies", ""),
    ("дача", "country house", "", ""),
    ("гора", "", "f.montagne/montagnes", ""),
    ("закат", "sunset", "", ""),
    (
        "рассвет",
        "sunrise",
        "m.lever de soleil/levers de soleil",
        "m.Sonnenaufgang/Sonnenaufgänge",
    ),
    ("пейзаж", "landscape", "", ""),
    ("вид", "view", "", "f.Aussicht/Aussichten"),
    ("удача", "luck", "", ""),
    ("радость", "joy", "", ""),
    ("команда", "", "f.équipe/équipes", ""),
    ("родина", "homeland", "", ""),
    ("звонок", "", "m.appel/appels", "m.Anruf/Anrufe"),
    ("свидание", "date", "m.rendez-vous/rendez-vous", ""),
];

/// The checked translation of `lemma` in `locale`, where the dictionary's first
/// meaning won't do (see [`GLOSSES`]).
pub fn gloss(lemma: &str, locale: Locale) -> Option<NounForms> {
    let &(_, en, fr, de) = GLOSSES.iter().find(|(l, ..)| *l == lemma)?;
    let text = match locale {
        Locale::En => en,
        Locale::Fr => fr,
        Locale::De => de,
        Locale::Ru => "",
    };
    if text.is_empty() {
        return None;
    }
    let (text, plural_only) = match text.strip_prefix('!') {
        Some(rest) => (rest, true),
        None => (text, false),
    };
    let (text, oblique) = match text.split_once('~') {
        Some((text, oblique)) => (text, Some(oblique.to_owned())),
        None => (text, None),
    };
    let (gender, text) = match text.split_once('.') {
        Some(("m", rest)) => (Some(Gender::Masculine), rest),
        Some(("f", rest)) => (Some(Gender::Feminine), rest),
        Some(("n", rest)) => (Some(Gender::Neuter), rest),
        _ => (None, text),
    };
    let (singular, plural) = match text.split_once('/') {
        Some((singular, plural)) => (singular, Some(plural.to_owned())),
        None => (text, None),
    };
    Some(NounForms {
        locale,
        singular: singular.to_owned(),
        plural,
        gender,
        plural_only,
        oblique,
    })
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn glosses_are_complete() {
        let mut seen = HashSet::new();
        for &(lemma, _, _, de) in GLOSSES {
            assert!(seen.insert(lemma), "{lemma} twice");
            for locale in [Locale::Fr, Locale::De] {
                let Some(noun) = gloss(lemma, locale) else {
                    continue;
                };
                assert!(noun.plural_only || noun.gender.is_some(), "{lemma}: {de}");
                assert!(noun.plural_only || noun.plural.is_some(), "{lemma}: {de}");
            }
        }
        let pilot = gloss("пилот", Locale::Fr).unwrap();
        assert_eq!(
            (pilot.singular.as_str(), pilot.gender, pilot.plural_only),
            ("pilote", Some(Gender::Masculine), false)
        );
        assert_eq!(gloss("пилот", Locale::De), None);
        assert!(gloss("каникулы", Locale::En).unwrap().plural_only);
    }
}
