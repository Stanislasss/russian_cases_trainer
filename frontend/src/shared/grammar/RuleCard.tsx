import { useTranslation } from 'react-i18next'
import { CaseRulesLink } from './CaseRulesLink'
import { explain, type Explanation, type Item, type Reason } from './explain'
import { answerLabel, type AnswerKind, endingLabel } from './format'
import { Listen } from './Listen'
import { type Case, CASES, type Column } from './paradigms'
import { useGrammarTexts } from './texts'
import type { Entry, GrammarTexts } from './texts/types'

interface Props {
  item: Item
  /** The wrong answer the player chose. */
  chosen: string
  gameCase: Case
  answerKind: AnswerKind
  /** Plays a Russian text; 🔊 buttons appear when given. */
  speak?: (text: string) => void
}

/** Why an answer is wrong: the word's rule, the right ending, and what is wrong with the choice. */
export function RuleCard({ item, chosen, gameCase, answerKind, speak }: Props) {
  const { t } = useTranslation()
  const g = useGrammarTexts()
  const e = explain(item, chosen, gameCase, answerKind)
  const chosenLabel = answerLabel(chosen, answerKind)
  const caseName = (c: Case) => t(`cases.${c}`)

  return (
    <aside className="space-y-3 rounded-lg border border-amber-300 bg-amber-50 p-4 text-sm">
      <h2 className="font-semibold">{g.explanation.title}</h2>
      <p>
        <span className="text-red-700 line-through">{chosenLabel}</span>{' '}
        <span className="mx-1 text-slate-400">→</span>
        <strong className="text-base text-green-800">{item.stressed_form}</strong>
        {speak && <Listen text={item.stressed_form} speak={speak} />}
      </p>

      {e.pronoun && (
        <div>
          <p className="font-medium">
            {g.paradigms.personal_pronoun}: {e.pronoun.lemma}
          </p>
          <ul className="mt-1 grid grid-cols-2 gap-x-3">
            {CASES.map((c) => (
              <li key={c} className={c === gameCase ? 'font-semibold text-green-800' : ''}>
                {caseName(c)}: {e.pronoun?.forms[c]}
              </li>
            ))}
          </ul>
        </div>
      )}

      {e.paradigm && e.paradigm !== 'personal_pronoun' && e.column && (
        <div>
          <p className="font-medium">
            {g.paradigms[e.paradigm]} · {caseName(gameCase)} · {g.columns[e.column]}
          </p>
          <p className="mt-1">
            {e.endings.map((ending, i) => (
              <span key={ending}>
                {i > 0 && ' / '}
                <span className={ending === item.answer ? 'font-bold text-green-800' : ''}>
                  {endingLabel(ending)}
                </span>
              </span>
            ))}
            {/* города́: not the -ы of the table. */}
            {e.exception && (
              <>
                <span className="mx-1 text-slate-400">→</span>
                <span className="font-bold text-green-800">{endingLabel(item.answer)}</span>
              </>
            )}
            {e.example && (
              <>
                <span className="ml-2 text-slate-600">({e.example})</span>
                {speak && <Listen text={e.example} speak={speak} />}
              </>
            )}
          </p>
          {e.animate !== undefined && (
            <p className="mt-1 text-slate-600">
              {e.animate ? g.explanation.animate : g.explanation.inanimate}
            </p>
          )}
        </div>
      )}

      {e.exception && <ExceptionNote exception={e.exception} answer={item.answer} g={g} />}
      {e.reason && (
        <ReasonNote
          reason={e.reason}
          chosen={chosenLabel}
          answer={answerLabel(item.answer, answerKind)}
          asked={e.column}
          g={g}
        />
      )}
      {e.chosenPronoun.length > 0 && (
        <p>
          {g.explanation.usedFor(
            chosenLabel,
            e.chosenPronoun.map((p) => `${p.lemma} — ${caseName(p.case)}`).join('; '),
          )}
        </p>
      )}
      {!e.paradigm && <p>{g.explanation.noTable}</p>}

      <CaseRulesLink gameCase={gameCase} anchor={e.paradigm ?? undefined} />
    </aside>
  )
}

/** A rule in a box: its title, then the details. */
function Rule({ title, detail }: Entry) {
  return (
    <p className="rounded bg-white/70 p-2">
      <span className="font-medium">{title}.</span> {detail}
    </p>
  )
}

/** Why the right ending isn't the one of the word's table. */
function ExceptionNote({
  exception,
  answer,
  g,
}: {
  exception: NonNullable<Explanation['exception']>
  answer: string
  g: GrammarTexts
}) {
  if (exception === 'other') return <p>{g.explanation.exception(endingLabel(answer))}</p>
  // The exception ids are typed per case; an explanation's belongs to its case.
  const entries = g.cases[exception.case].exceptions as Record<string, Entry>
  return <Rule {...entries[exception.id]} />
}

/** What is wrong with the choice. */
function ReasonNote({
  reason,
  chosen,
  answer,
  asked,
  g,
}: {
  reason: Reason
  chosen: string
  answer: string
  asked?: Column
  g: GrammarTexts
}) {
  const columns = (names: Column[]) => names.map((c) => g.columns[c]).join(', ')
  const text = g.explanation
  switch (reason.kind) {
    case 'spelling':
      return <Rule {...g.spelling[reason.rule]} />
    case 'stressedO':
      return <p>{text.stressedO}</p>
    case 'yo':
      return <p>{reason.stressed ? text.stressedYo : text.unstressedYo}</p>
    case 'stem':
      return <p>{reason.soft ? text.softStem(answer, chosen) : text.hardStem(answer, chosen)}</p>
    case 'animacy':
      return <p>{reason.animate ? text.onlyThings(chosen) : text.onlyLiving(chosen)}</p>
    case 'column':
      return <p>{text.column(chosen, columns(reason.columns), asked ? g.columns[asked] : '')}</p>
    case 'genitivePlural':
      return <p>{text.genitivePlural}</p>
    case 'otherWords':
      return (
        <p>
          {text.usedFor(
            chosen,
            reason.owners
              .map((o) => `${g.paradigms[o.paradigm]}, ${columns(o.columns)} (${o.example})`)
              .join('; '),
          )}
        </p>
      )
  }
}
