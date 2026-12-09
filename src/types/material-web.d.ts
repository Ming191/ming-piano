import type { DetailedHTMLProps, HTMLAttributes } from 'react';

type MdElem<T = HTMLElement> = DetailedHTMLProps<HTMLAttributes<T>, T> & Record<string, unknown>;

declare module 'react' {
  namespace JSX {
    interface IntrinsicElements {
      'md-filled-button': MdElem;
      'md-filled-tonal-button': MdElem;
      'md-outlined-button': MdElem;
      'md-icon-button': MdElem;
      'md-filled-tonal-icon-button': MdElem;
      'md-chip-set': MdElem;
      'md-filter-chip': MdElem;
      'md-dialog': MdElem;
      'md-menu': MdElem;
      'md-menu-item': MdElem;
      'md-slider': MdElem;
      'md-switch': MdElem;
    }
  }
}
