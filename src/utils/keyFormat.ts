export function formatKeyLabel(label: string): string {
  if (label === 'Play') return 'PrtSc';
  if (label === 'Stop') return 'Pause';
  if (label === 'Rec') return 'ScrLk';
  return label;
}
