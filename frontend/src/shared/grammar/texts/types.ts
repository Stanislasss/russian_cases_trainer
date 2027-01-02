import type { ExceptionId, SpellingRule, UseId } from '../cases'
import type { Case, Column, Group, Paradigm } from '../paradigms'

export interface Entry {
  title: string
  detail?: string
}

export interface UseEntry extends Entry {
  /** Translations of the use's Russian examples, in the same order (none in Russian). */
  translations?: string[]
}

export type CaseTexts = {
  [C in Case]: {
    purpose: string
    uses: Record<UseId<C>, UseEntry>
    exceptions: Record<ExceptionId<C>, Entry>
  }
}

/** Everything the rules pages and explanations say, in one UI language. */
export interface GrammarTexts {
  title: string
  intro: string[]
  /** Sentence frames (by template id) whose subject is easily taken for an object. */
  frameNotes: Record<'nom.live' | 'nom.table' | 'nom.where', string>
  overview: string
  questions: string
  uses: string
  endings: string
  exceptions: string
  spellingRules: string
  personalPronouns: string
  nForms: string
  indeclinable: Entry
  animacy: string
  practise: string
  allRules: string
  readMore: string
  explanation: {
    title: string
    correct: string
    yourChoice: string
    /** "-ом is used for: …" */
    usedFor: (ending: string, owners: string) => string
    /** The choice is this word's ending in another number or gender. */
    column: (ending: string, columns: string, asked: string) => string
    /** The accusative of a living being, of a thing. */
    animate: string
    inanimate: string
    /** The choice is the accusative for the other of the two. */
    onlyLiving: (ending: string) => string
    onlyThings: (ending: string) => string
    /** -ам and -ям: which one a soft (hard) stem takes. */
    softStem: (ending: string, chosen: string) => string
    hardStem: (ending: string, chosen: string) => string
    stressedO: string
    stressedYo: string
    unstressedYo: string
    genitivePlural: string
    /** The right ending is irregular and no listed exception covers it. */
    exception: (ending: string) => string
    noTable: string
    continue: string
  }
  groups: Record<Group, string>
  columns: Record<Column, string>
  paradigms: Record<Paradigm, string>
  spelling: Record<SpellingRule, Entry>
  cases: CaseTexts
}
