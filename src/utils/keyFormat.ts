import type { LabelMode, ScoreNote } from '../desktop/contracts';
import { practiceLabels } from '../features/keyboard/layout';

export function formatPracticeLabel(mode: LabelMode, key = '', noteName = '', separator = ' '): string {
  if (mode === 'notes') return noteName || key;
  if (mode === 'both' && key && noteName && key !== noteName) return `${key}${separator}${noteName}`;
  return key || noteName;
}

export function formatScoreNote(mode: LabelMode, note: ScoreNote): string {
  return formatPracticeLabel(mode, practiceLabels.get(note.webCode), note.noteName);
}
