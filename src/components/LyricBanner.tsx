import React from 'react';
import { AnimatePresence, motion } from 'framer-motion';

interface LyricBannerProps {
  lyric: string;
}

export const LyricBanner: React.FC<LyricBannerProps> = ({ lyric }) => {
  return (
    <AnimatePresence mode="wait">
      {lyric && (
        <motion.div
          key={lyric}
          initial={{ opacity: 0, y: -4 }}
          animate={{ opacity: 1, y: 0 }}
          exit={{ opacity: 0, y: -4 }}
          transition={{ duration: 0.16, ease: [0.2, 0, 0, 1] }}
          className="rounded-2xl px-4 py-2 text-center text-sm font-medium italic border"
          style={{
            background: 'var(--md-primary-container)',
            color: 'var(--md-on-primary-container)',
            borderColor: 'transparent',
          }}
        >
          ♪ {lyric}
        </motion.div>
      )}
    </AnimatePresence>
  );
};
