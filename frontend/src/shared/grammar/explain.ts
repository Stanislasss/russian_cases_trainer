// Why an answer in the endings game is wrong, worked out from the ending tables.
import type { Schemas } from '../api/client'
import type { ExceptionId, SpellingRule } from './cases'
import type { AnswerKind } from './format'
import {
  type Case,
  type Cell,
  type Column,
  type Group,
  PERSONAL_PRONOUNS,
  type Paradigm,
  TABLES,
  type TableParadigm,
} from './paradigms'

export type Item = Schemas['EndingsItem']

/** A type of words that takes the chosen ending in this case, and where. */
export interface Owner {
  paradigm: TableParadigm
  columns: Column[]
  example: string
}

/** An entry of the rules page's exceptions. */
export type ExceptionRef = { [C in Case]: { case: C; id: ExceptionId<C> } }[Case]

/** What is wrong with the choice: the one reason that fits this mistake best. */
export type Reason =
  /** кни́гы: right, but for the spelling of its first letter. */
  | { kind: 'spelling'; rule: SpellingRule }
  /** ножем: after ж ш щ ч ц a stressed ending keeps its о. */
  | { kind: 'stressedO' }
  /** словарем for словарём, or това́рищём for това́рищем. */
  | { kind: 'yo'; stressed: boolean }
  /** The hard ending on a soft stem (слова́ра), or the other way round. */
  | { kind: 'stem'; soft: boolean }
  /** The accusative of a thing for a living being, or the other way round. */
  | { kind: 'animacy'; animate: boolean }
  /** The word's ending in another number or gender. */
  | { kind: 'column'; columns: Column[] }
  /** One of the genitive plural endings of this type of noun, but not this word's. */
  | { kind: 'genitivePlural' }
  /** The ending of other types of words. */
  | { kind: 'otherWords'; owners: Owner[] }

export interface Explanation {
  /** The table the word follows; null for irregular words. */
  paradigm: Paradigm | null
  column?: Column
  /** The endings this word can take there, spelled as this word spells them. */
  endings: string[]
  /** The table's example, if it shows the right ending. */
  example?: string
  /** Accusative that depends on it: whether the word names a living being. */
  animate?: boolean
  /** The right ending isn't the regular one (города́); 'other' if no rule covers it. */
  exception?: ExceptionRef | 'other'
  reason?: Reason
  /** For personal pronouns: the word's row, and the rows/cases the choice belongs to. */
  pronoun?: (typeof PERSONAL_PRONOUNS)[number]
  chosenPronoun: { lemma: string; case: Case }[]
}

const STRESS = '\u0301'
const VELARS = 'гкх'
const SIBILANTS = 'жшщч'
const VOWELS = 'аэиоуыяеёю'
const plain = (s: string) => s.replaceAll(STRESS, '').toLowerCase()

/** Adjective-like tables are compared with each other, noun tables with nouns. */
const FAMILY: Record<Group, 'nouns' | 'agreeing'> = {
  nouns: 'nouns',
  adjectives: 'agreeing',
  pronouns: 'agreeing',
  surnames: 'agreeing',
}

/** The column of a table that an item's form sits in. */
export function columnOf(paradigm: TableParadigm, item: Item): Column | undefined {
  const columns = TABLES[paradigm].columns
  if (columns.includes('singular') || item.number === 'plural') return item.number
  return item.gender ?? undefined
}

export function explain(
  item: Item,
  chosen: string,
  gameCase: Case,
  answerKind: AnswerKind,
): Explanation {
  const base: Explanation = {
    paradigm: item.paradigm ?? null,
    endings: [],
    chosenPronoun: [],
  }
  if (answerKind === 'whole_form' || item.paradigm === 'personal_pronoun') {
    return { ...base, ...explainPronoun(item, chosen) }
  }
  if (!item.paradigm) return base

  const paradigm = item.paradigm
  const column = columnOf(paradigm, item)
  const cell = column && TABLES[paradigm].cells[gameCase][column]
  if (!column || !cell) {
    return { ...base, reason: otherWords(paradigm, column, gameCase, chosen) }
  }

  const answer = item.answer
  const word = { paradigm, last: stemLast(item), answer }
  const spelled = spell(cell, word)
  const regular = spelled.includes(answer)
  const exception = regular ? undefined : exceptionOf(item, paradigm, gameCase, column)
  const animate = cell.animacy ? isAnimate(item, paradigm, column, word) : undefined

  return {
    ...base,
    column,
    endings: fitting(spelled, word),
    example: cell.endings.includes(answer) ? cell.example : undefined,
    animate,
    exception,
    reason: reasonFor(item, chosen, gameCase, column, word, cell, exception !== undefined),
  }
}

interface Word {
  paradigm: TableParadigm
  /** The last letter of the stem. */
  last: string
  answer: string
}

/** The letter before the ending; for nouns without a stem letter, ''. */
function stemLast(item: Item): string {
  return plain(item.stressed_form).at(-item.answer.length - 1) ?? ''
}

/**
 * A cell's endings as this word spells them. The tables of adjectives show
 * но́вый only, so ру́сский and хоро́ший get their и and е here; the noun tables
 * list both spellings already.
 */
function spell(cell: Cell, { paradigm, last }: Word): string[] {
  if (TABLES[paradigm].group === 'nouns') return cell.endings
  const spelled = cell.endings.map((ending) => {
    if (ending.startsWith('ы') && (VELARS + SIBILANTS).includes(last)) return 'и' + ending.slice(1)
    // The endings of но́вый are never stressed, those of большо́й always.
    if (paradigm === 'adjective_hard' && ending.startsWith('о') && (SIBILANTS + 'ц').includes(last))
      return 'е' + ending.slice(1)
    return ending
  })
  return [...new Set(spelled)]
}

/** A cell's endings in the spelling of the table and in the word's own. */
function allSpellings(cell: Cell, word: Word): string[] {
  return [...new Set([...cell.endings, ...spell(cell, word)])]
}

/** Without the spellings that only other stems take: кни́га has и, not ы. */
function fitting(endings: string[], { last, answer }: Word): string[] {
  const kept = endings.filter((ending) => {
    if (ending === answer) return true
    if (isPair(ending, answer)) return false
    if (ending === 'й') return VOWELS.includes(last)
    return true
  })
  return kept.length > 0 ? kept : endings
}

/** An ending with its hard letter: я → а, ём → ом. The zero ending pairs with -ь. */
function hardened(ending: string): string {
  if (ending === 'ь') return ''
  const hard = { я: 'а', ю: 'у', и: 'ы', е: 'о', ё: 'о' }[ending[0]]
  return hard ? hard + ending.slice(1).replace('я', 'а').replace('ю', 'у') : ending
}

/** Two spellings of one ending: -а and -я, -ом and -ем, -ов and -ев. */
function isPair(a: string, b: string): boolean {
  if (a === b) return false
  const single = a.length <= 1 && b.length <= 1
  // A lone -е or -ё is no spelling of -о or -ы, but an ending of its own.
  if (single && [a, b].some((e) => e === 'е' || e === 'ё')) return a + b === 'её' || a + b === 'ёе'
  return hardened(a) === hardened(b)
}

function reasonFor(
  item: Item,
  chosen: string,
  gameCase: Case,
  column: Column,
  word: Word,
  cell: Cell,
  exceptional: boolean,
): Reason | undefined {
  const { paradigm, last } = word
  const table = TABLES[paradigm]
  const spelled = spell(cell, word)
  // The exception says it all: -ы would be the regular ending of города́.
  if (exceptional && (spelled.includes(chosen) || cell.endings.includes(chosen))) return undefined

  const pair = pairReason(chosen, word)
  if (pair) return pair

  const animate = cell.animacy ? isAnimate(item, paradigm, column, word) : undefined
  if (animate !== undefined) {
    const { thing, being } = animacySides(paradigm, column, word)
    const [mine, other] = animate ? [being, thing] : [thing, being]
    if (!mine.includes(chosen) && other.includes(chosen)) return { kind: 'animacy', animate }
  }

  if (spelled.includes(chosen)) return { kind: 'genitivePlural' }

  const others = otherWords(paradigm, column, gameCase, chosen)
  // вод|∅ for во́ду: rather the accusative of стол than that of a plural like же́нщин.
  const nouns = table.group === 'nouns'
  if (nouns && gameCase === 'accusative' && others?.owners.some((o) => o.columns.includes(column)))
    return others

  const columns = table.columns.filter((c) => {
    const other = table.cells[gameCase][c]
    return c !== column && other && allSpellings(other, word).includes(chosen)
  })
  // A lone -й only follows vowels: after a consonant it is other words' ending.
  if (columns.length > 0 && (chosen !== 'й' || VOWELS.includes(last))) {
    return { kind: 'column', columns }
  }
  return others
}

/** The choice is the right ending with the wrong first letter: why this letter. */
function pairReason(chosen: string, { paradigm, last, answer }: Word) {
  if (!isPair(chosen, answer)) return undefined
  const from = chosen[0]
  const to = answer[0]
  const hushing = (SIBILANTS + 'ц').includes(last)
  const reason = (r: Reason) => r

  if (from === 'ы' && to === 'и' && (VELARS + SIBILANTS).includes(last))
    return reason({ kind: 'spelling', rule: 'yi' })
  if ((from === 'я' && to === 'а') || (from === 'ю' && to === 'у'))
    return reason(hushing ? { kind: 'spelling', rule: 'au' } : { kind: 'stem', soft: false })
  if (from === 'е' && to === 'ё') return reason({ kind: 'yo', stressed: true })
  if (from === 'ё' && to === 'е') return reason({ kind: 'yo', stressed: false })
  if (from === 'о' && to === 'е' && hushing)
    return reason({ kind: 'spelling', rule: 'unstressedE' })
  // Only a stressed ending has о there, even where the word's stress isn't known (тиражо́м).
  if (to === 'о' && hushing) return reason({ kind: 'stressedO' })
  // э́тот mixes hard and soft endings (э́того, э́тих): its table is all there is to say.
  if (paradigm === 'pronoun_etot') return undefined
  return reason({ kind: 'stem', soft: hardened(answer) !== answer })
}

/** The nominative and genitive endings that an accusative is chosen from. */
function animacySides(paradigm: TableParadigm, column: Column, word: Word) {
  const { nominative, genitive } = TABLES[paradigm].cells
  const side = (cell?: Cell) => (cell ? allSpellings(cell, word) : [])
  return { thing: side(nominative[column]), being: side(genitive[column]) }
}

function isAnimate(item: Item, paradigm: TableParadigm, column: Column, word: Word) {
  if (item.animacy) return item.animacy === 'animate'
  const { thing, being } = animacySides(paradigm, column, word)
  if (being.includes(word.answer)) return true
  // Plurals in -а́/-я́ look like no genitive plural, so they are nominatives.
  return thing.includes(word.answer) || ['а', 'я', 'и', 'ы'].includes(word.answer)
    ? false
    : undefined
}

/** Other types of words with this ending: the most similar ones. */
function otherWords(
  paradigm: TableParadigm,
  column: Column | undefined,
  gameCase: Case,
  chosen: string,
): Extract<Reason, { kind: 'otherWords' }> | undefined {
  const group = TABLES[paradigm].group
  const owners = (Object.keys(TABLES) as TableParadigm[])
    .filter((other) => other !== paradigm)
    .flatMap((other) => {
      const cells = TABLES[other].cells[gameCase]
      const columns = TABLES[other].columns.filter((c) => cells[c]?.endings.includes(chosen))
      const shown = columns.find((c) => c === column) ?? columns[0]
      const example = shown && cells[shown]?.example
      return example ? [{ paradigm: other, columns, example }] : []
    })
  const rank = (o: Owner) => {
    const other = TABLES[o.paradigm].group
    const elsewhere = column && !o.columns.includes(column) ? 1 : 0
    if (other === group) return elsewhere
    return (FAMILY[other] === FAMILY[group] ? 2 : 4) + elsewhere
  }
  const best = Math.min(...owners.map(rank))
  const closest = owners.filter((o) => rank(o) === best)
  return closest.length > 0 ? { kind: 'otherWords', owners: closest.slice(0, 3) } : undefined
}

/** Why the right ending isn't in the word's table. */
function exceptionOf(
  item: Item,
  paradigm: TableParadigm,
  gameCase: Case,
  column: Column,
): ExceptionRef | 'other' {
  const { answer } = item
  if (plain(item.stressed_lemma) === 'путь') return { case: 'dative', id: 'put' }
  if (column === 'plural' && TABLES[paradigm].group === 'nouns') {
    const masculine = paradigm.startsWith('noun_masculine')
    if (gameCase === 'nominative' || gameCase === 'accusative') {
      if (masculine && (answer === 'а' || answer === 'я'))
        return { case: 'nominative', id: 'stressedA' }
      if (paradigm === 'noun_neuter_o' && answer === 'и')
        return { case: 'nominative', id: 'neuterI' }
    }
    if (gameCase === 'genitive' || gameCase === 'accusative')
      return { case: 'genitive', id: 'irregularPlural' }
    if (answer === 'ьми') return { case: 'instrumental', id: 'lyudmi' }
  }
  return 'other'
}

function explainPronoun(item: Item, chosen: string): Partial<Explanation> {
  const words = (text: string) =>
    plain(text)
      .split(/[^а-яё]+/)
      .filter(Boolean)
  const lemma = plain(item.stressed_lemma)
  const pronoun = PERSONAL_PRONOUNS.find((p) => words(p.lemma).includes(lemma))
  const chosenPronoun = PERSONAL_PRONOUNS.flatMap((p) =>
    (Object.entries(p.forms) as [Case, string][])
      .filter(([, forms]) => words(forms).includes(plain(chosen)))
      .map(([c]) => ({ lemma: p.lemma, case: c })),
  )
  return { pronoun, chosenPronoun }
}
