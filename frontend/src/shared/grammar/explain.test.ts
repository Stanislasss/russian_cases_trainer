import { describe, expect, test } from 'vitest'
import { explain, type Item } from './explain'
import type { Case } from './paradigms'

function item(over: Partial<Item>): Item {
  return {
    lexeme_id: 1,
    stressed_lemma: 'кни́га',
    translations: {},
    number: 'singular',
    gender: null,
    animacy: null,
    answer: 'ой',
    accepted: ['ой', 'ою'],
    stressed_form: 'кни́гой',
    paradigm: 'noun_a',
    ...over,
  }
}

/** A noun's form, e.g. noun('noun_a', 'кни́г', '', 'plural'). */
const noun = (
  paradigm: Item['paradigm'],
  stressed_form: string,
  answer: string,
  number: Item['number'] = 'singular',
) => item({ stressed_lemma: 'x', paradigm, stressed_form, answer, number })

const adjective = (over: Partial<Item>) =>
  item({ paradigm: 'adjective_hard', gender: 'masculine', ...over })

const reason = (i: Item, chosen: string, gameCase: Case) =>
  explain(i, chosen, gameCase, 'ending').reason

describe('nouns', () => {
  test('an ending of other words is shown with theirs', () => {
    const e = explain(item({}), 'ом', 'instrumental', 'ending')
    expect(e.column).toBe('singular')
    expect(e.endings).toContain('ой')
    expect(e.reason).toMatchObject({
      kind: 'otherWords',
      owners: [
        { paradigm: 'noun_masculine_hard', columns: ['singular'] },
        { paradigm: 'noun_masculine_sibilant' },
        { paradigm: 'noun_neuter_o' },
      ],
    })
  })

  test('the ending of the other number is called that', () => {
    expect(reason(item({}), 'ами', 'instrumental')).toEqual({ kind: 'column', columns: ['plural'] })
    const books = noun('noun_a', 'кни́г', '', 'plural')
    expect(reason(books, 'и', 'genitive')).toEqual({ kind: 'column', columns: ['singular'] })
  })

  test('spelling rules are given only when they are the mistake', () => {
    const book = noun('noun_a', 'кни́ги', 'и')
    expect(reason(book, 'ы', 'genitive')).toEqual({ kind: 'spelling', rule: 'yi' })
    expect(reason(book, 'а', 'genitive')?.kind).toBe('otherWords')
    // Only the spelling this word has.
    expect(explain(book, 'ы', 'genitive', 'ending').endings).toEqual(['и'])
  })

  test('е and о after ж ш щ ч ц depend on the stress', () => {
    const month = noun('noun_masculine_hard', 'ме́сяцем', 'ем')
    expect(reason(month, 'ом', 'instrumental')).toEqual({ kind: 'spelling', rule: 'unstressedE' })
    const knife = noun('noun_masculine_sibilant', 'ножо́м', 'ом')
    expect(reason(knife, 'ем', 'instrumental')).toEqual({ kind: 'stressedO' })
    // No stress mark in the word list: о alone says that the ending is stressed.
    const run = noun('noun_masculine_sibilant', 'тиражом', 'ом')
    expect(reason(run, 'ем', 'instrumental')).toEqual({ kind: 'stressedO' })
  })

  test('ё is for stressed endings', () => {
    const dictionary = noun('noun_masculine_soft_sign', 'словарём', 'ём')
    expect(reason(dictionary, 'ем', 'instrumental')).toEqual({ kind: 'yo', stressed: true })
    const teacher = noun('noun_masculine_soft_sign', 'учи́телем', 'ем')
    expect(reason(teacher, 'ём', 'instrumental')).toEqual({ kind: 'yo', stressed: false })
  })

  test('soft and hard stems', () => {
    const dictionary = noun('noun_masculine_soft_sign', 'словаря́', 'я')
    expect(reason(dictionary, 'а', 'genitive')).toEqual({ kind: 'stem', soft: true })
    const table = noun('noun_masculine_hard', 'стола́', 'а')
    expect(reason(table, 'я', 'genitive')).toEqual({ kind: 'stem', soft: false })
  })

  test('the accusative says whether the noun is a living being', () => {
    const student = noun('noun_masculine_hard', 'студе́нта', 'а')
    expect(explain(student, '', 'accusative', 'ending')).toMatchObject({
      animate: true,
      reason: { kind: 'animacy', animate: true },
    })
    const tables = noun('noun_masculine_hard', 'столы́', 'ы', 'plural')
    expect(explain(tables, 'ов', 'accusative', 'ending')).toMatchObject({
      animate: false,
      reason: { kind: 'animacy', animate: false },
    })
  })

  test('irregular endings are called exceptions', () => {
    const cities = noun('noun_masculine_hard', 'города́', 'а', 'plural')
    expect(explain(cities, 'ы', 'nominative', 'ending')).toMatchObject({
      exception: { case: 'nominative', id: 'stressedA' },
      reason: undefined,
    })
    const apples = noun('noun_neuter_o', 'я́блоки', 'и', 'plural')
    expect(explain(apples, 'а', 'nominative', 'ending').exception).toEqual({
      case: 'nominative',
      id: 'neuterI',
    })
    expect(explain(item({}), 'ом', 'instrumental', 'ending').exception).toBeUndefined()
  })

  test('the genitive plural explains its choice of endings', () => {
    const candles = noun('noun_a', 'свече́й', 'ей', 'plural')
    expect(reason(candles, '', 'genitive')).toEqual({ kind: 'genitivePlural' })
  })

  test('irregular words have no table', () => {
    const e = explain(item({ paradigm: null }), 'ом', 'instrumental', 'ending')
    expect(e.reason).toBeUndefined()
    expect(e.paradigm).toBeNull()
  })
})

describe('adjectives', () => {
  test('the ending of another gender is called that', () => {
    const blue = adjective({ answer: 'ого', stressed_form: 'но́вого' })
    expect(reason(blue, 'ой', 'genitive')).toEqual({ kind: 'column', columns: ['feminine'] })
    const her = adjective({ gender: 'feminine', answer: 'ой', stressed_form: 'но́вой' })
    expect(reason(her, 'ого', 'genitive')).toEqual({
      kind: 'column',
      columns: ['masculine', 'neuter'],
    })
  })

  test('the accusative depends on animacy', () => {
    const e = explain(
      adjective({ animacy: 'animate', answer: 'ого', stressed_form: 'но́вого' }),
      'ый',
      'accusative',
      'ending',
    )
    expect(e.animate).toBe(true)
    expect(e.reason).toEqual({ kind: 'animacy', animate: true })
  })

  test('ру́сский and хоро́ший show their own spelling', () => {
    const russian = adjective({
      number: 'plural',
      gender: null,
      answer: 'их',
      stressed_form: 'ру́сских',
    })
    const e = explain(russian, 'ых', 'genitive', 'ending')
    expect(e.endings).toEqual(['их'])
    expect(e.exception).toBeUndefined()
    expect(e.reason).toEqual({ kind: 'spelling', rule: 'yi' })

    const good = adjective({ answer: 'его', stressed_form: 'хоро́шего' })
    expect(explain(good, 'ого', 'genitive', 'ending')).toMatchObject({
      endings: ['его'],
      reason: { kind: 'spelling', rule: 'unstressedE' },
    })
    // The feminine as хоро́ший has it.
    expect(reason(good, 'ей', 'genitive')).toEqual({ kind: 'column', columns: ['feminine'] })
  })
})

test('personal pronouns are explained with their row', () => {
  const e = explain(
    item({
      stressed_lemma: 'я',
      paradigm: 'personal_pronoun',
      answer: 'мне',
      stressed_form: 'мне',
    }),
    'меня',
    'dative',
    'whole_form',
  )
  expect(e.pronoun?.lemma).toBe('я')
  expect(e.chosenPronoun).toEqual([
    { lemma: 'я', case: 'genitive' },
    { lemma: 'я', case: 'accusative' },
  ])
})
