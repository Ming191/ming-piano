import React, { useEffect, useMemo, useRef } from 'react';
import type { ScoreNote } from '../desktop/contracts';

const BLACK_SET = new Set([1, 3, 6, 8, 10]);

interface KeyGeometry {
  xPct: number;
  wPct: number;
  isBlack: boolean;
}

function buildKeyGeometries(startMidi: number, endMidi: number): Map<number, KeyGeometry> {
  const whites: number[] = [];
  const blacks: { midi: number; whiteIndex: number }[] = [];
  for (let m = startMidi; m <= endMidi; m++) {
    if (BLACK_SET.has(m % 12)) {
      blacks.push({ midi: m, whiteIndex: whites.length - 1 });
    } else {
      whites.push(m);
    }
  }
  const whiteW = 1 / whites.length;
  const map = new Map<number, KeyGeometry>();
  whites.forEach((m, idx) => {
    map.set(m, { xPct: idx * whiteW, wPct: whiteW, isBlack: false });
  });
  for (const b of blacks) {
    map.set(b.midi, {
      xPct: (b.whiteIndex + 0.68) * whiteW,
      wPct: whiteW * 0.64,
      isBlack: true,
    });
  }
  return map;
}

interface Particle {
  x: number;
  y: number;
  vx: number;
  vy: number;
  life: number;
  maxLife: number;
  size: number;
  color: string;
}

interface PianoWaterfallProps {
  notes: ScoreNote[];
  transpose: number;
  isPlaying: boolean;
  getPlaybackMs: () => number;
  pausedPosition: number;
  startMidi?: number;
  endMidi?: number;
  lookaheadMs?: number;
}

export const PianoWaterfall: React.FC<PianoWaterfallProps> = React.memo(
  ({
    notes,
    transpose,
    isPlaying,
    getPlaybackMs,
    pausedPosition,
    startMidi = 36,
    endMidi = 96,
    lookaheadMs = 2600,
  }) => {
    const canvasRef = useRef<HTMLCanvasElement | null>(null);
    const particlesRef = useRef<Particle[]>([]);
    const triggeredSetRef = useRef<Set<number>>(new Set());
    const lastMsRef = useRef<number>(0);
    const pausedMs = isPlaying ? null : pausedPosition;

    const geometries = useMemo(() => buildKeyGeometries(startMidi, endMidi), [startMidi, endMidi]);
    const cOctaves = useMemo(() => {
      const list: number[] = [];
      for (let m = startMidi; m <= endMidi; m++) {
        if (m % 12 === 0) list.push(m);
      }
      return list;
    }, [startMidi, endMidi]);

    useEffect(() => {
      triggeredSetRef.current.clear();
      particlesRef.current = [];
    }, [notes]);

    useEffect(() => {
      const canvas = canvasRef.current;
      if (!canvas) return;
      const ctx = canvas.getContext('2d');
      if (!ctx) return;

      let rafId = 0;

      const draw = () => {
        const dpr = Math.min(2, window.devicePixelRatio || 1);
        const rect = canvas.getBoundingClientRect();
        const w = Math.max(1, Math.floor(rect.width));
        const h = Math.max(1, Math.floor(rect.height));
        if (canvas.width !== Math.floor(w * dpr) || canvas.height !== Math.floor(h * dpr)) {
          canvas.width = Math.floor(w * dpr);
          canvas.height = Math.floor(h * dpr);
        }

        ctx.setTransform(dpr, 0, 0, dpr, 0, 0);

        const nowMs = pausedMs ?? getPlaybackMs();
        if (nowMs < lastMsRef.current - 120) {
          triggeredSetRef.current.clear();
        }
        lastMsRef.current = nowMs;

        // Flat deep stage backdrop
        ctx.fillStyle = '#0e1017';
        ctx.fillRect(0, 0, w, h);

        // Subtle vertical octave guide lines
        ctx.strokeStyle = 'rgba(255, 255, 255, 0.055)';
        ctx.lineWidth = 1;
        for (const cMidi of cOctaves) {
          const g = geometries.get(cMidi);
          if (!g) continue;
          const x = Math.round(g.xPct * w) + 0.5;
          ctx.beginPath();
          ctx.moveTo(x, 0);
          ctx.lineTo(x, h);
          ctx.stroke();
        }

        // Subtle horizontal beat-grid shimmer
        const pxPerMs = h / lookaheadMs;
        const gridStepMs = 500;
        const firstGrid = Math.ceil(nowMs / gridStepMs) * gridStepMs;
        ctx.strokeStyle = 'rgba(255, 255, 255, 0.03)';
        for (let t = firstGrid; t < nowMs + lookaheadMs; t += gridStepMs) {
          const y = h - (t - nowMs) * pxPerMs;
          ctx.beginPath();
          ctx.moveTo(0, y);
          ctx.lineTo(w, y);
          ctx.stroke();
        }

        // Draw falling notes
        const winStart = nowMs - 180;
        const winEnd = nowMs + lookaheadMs;

        for (let i = 0; i < notes.length; i++) {
          const n = notes[i];
          if (n.tOff < winStart || n.tiedFromPrevious) continue;
          if (n.tOn > winEnd) break;

          // Outside the viewport is not the same pitch as its nearest edge.
          const playMidi = n.midi + transpose;
          const geo = geometries.get(playMidi);
          if (!geo) continue;

          const pad = geo.isBlack ? 1 : 2;
          const x = geo.xPct * w + pad * 0.5;
          const barW = Math.max(6, geo.wPct * w - pad);
          const yBottom = h - (n.tOn - nowMs) * pxPerMs;
          const yTop = h - (n.tOff - nowMs) * pxPerMs;
          const clampedBottom = Math.min(h, yBottom);
          const drawH = Math.max(4, clampedBottom - yTop);
          if (drawH <= 0 || clampedBottom <= 0) continue;

          const isRH = n.hand === 0;
          const isHitting = n.tOn <= nowMs && n.tOff >= nowMs;
          const dur = Math.max(1, n.tOff - n.tOn);
          const progress = isHitting ? Math.min(1, Math.max(0, (nowMs - n.tOn) / dur)) : 0;
          // Smooth attack fade-in over first 120ms so glow doesn't flash abruptly
          const hitEase = isHitting ? Math.min(1, Math.max(0, (nowMs - n.tOn) / 120)) : 0;

          // Spawn artistic sparks when note hits keyboard horizon
          if (isPlaying && isHitting && !triggeredSetRef.current.has(i)) {
            triggeredSetRef.current.add(i);
            const sparkColor = isRH ? '#9cb4ff' : '#7ef0bc';
            const cx = x + barW * 0.5;
            for (let s = 0; s < 3; s++) {
              if (particlesRef.current.length > 48) particlesRef.current.shift();
              particlesRef.current.push({
                x: cx + (Math.random() - 0.5) * barW * 0.6,
                y: h - 2,
                vx: (Math.random() - 0.5) * 0.8,
                vy: -(0.9 + Math.random() * 1.5),
                life: 1,
                maxLife: 24 + Math.random() * 16,
                size: 1.5 + Math.random() * 1.8,
                color: sparkColor,
              });
            }
          }

          // Smoothly rising impact glow at bottom horizon when active
          if (isHitting && hitEase > 0.02) {
            const cx = x + barW * 0.5;
            const glowAlpha = 0.45 * hitEase;
            const glow = ctx.createRadialGradient(cx, h, 2, cx, h, barW * 2.2);
            glow.addColorStop(
              0,
              isRH ? `rgba(130, 165, 255, ${glowAlpha})` : `rgba(92, 232, 168, ${glowAlpha})`
            );
            glow.addColorStop(1, 'rgba(0, 0, 0, 0)');
            ctx.fillStyle = glow;
            ctx.fillRect(cx - barW * 2.2, h - barW * 2.2, barW * 4.4, barW * 2.2);
          }

          const baseColor = isRH
            ? geo.isBlack
              ? 'rgba(92, 121, 230, 0.52)'
              : 'rgba(141, 168, 255, 0.46)'
            : geo.isBlack
            ? 'rgba(43, 158, 108, 0.52)'
            : 'rgba(95, 216, 159, 0.46)';

          const litColor = isRH ? 'rgba(192, 212, 255, 0.92)' : 'rgba(165, 248, 210, 0.92)';

          const r = Math.min(7, barW * 0.35, drawH * 0.45);

          ctx.save();
          ctx.shadowColor = isRH
            ? `rgba(141, 168, 255, ${0.22 + 0.48 * hitEase})`
            : `rgba(95, 216, 159, ${0.22 + 0.48 * hitEase})`;
          ctx.shadowBlur = 7 + 12 * hitEase;

          if (isHitting) {
            // Progressive fill rising smoothly from the bottom of the note bar
            const barGrad = ctx.createLinearGradient(x, yTop, x, clampedBottom);
            const split = Math.max(0.05, Math.min(0.95, 1 - progress));
            barGrad.addColorStop(0, baseColor);
            barGrad.addColorStop(Math.max(0, split - 0.12), baseColor);
            barGrad.addColorStop(split, litColor);
            barGrad.addColorStop(1, litColor);
            ctx.fillStyle = barGrad;
          } else {
            ctx.fillStyle = baseColor;
          }

          ctx.beginPath();
          ctx.roundRect(x, yTop, barW, drawH, r);
          ctx.fill();
          ctx.restore();
        }

        // Update & draw rising sparks
        const nextParticles: Particle[] = [];
        for (const p of particlesRef.current) {
          p.x += p.vx;
          p.y += p.vy;
          p.life += 1;
          const alpha = Math.max(0, 1 - p.life / p.maxLife);
          if (alpha > 0.02) {
            ctx.globalAlpha = alpha;
            ctx.fillStyle = p.color;
            ctx.beginPath();
            ctx.arc(p.x, p.y, p.size, 0, Math.PI * 2);
            ctx.fill();
            nextParticles.push(p);
          }
        }
        ctx.globalAlpha = 1;
        particlesRef.current = nextParticles;

        // Clean flat horizon line right above keys
        ctx.fillStyle = 'rgba(255, 255, 255, 0.14)';
        ctx.fillRect(0, h - 1, w, 1);

        if (isPlaying || particlesRef.current.length > 0) {
          rafId = requestAnimationFrame(draw);
        }
      };

      const resizeObserver = !isPlaying ? new ResizeObserver(() => {
        if (rafId) cancelAnimationFrame(rafId);
        rafId = 0;
        draw();
      }) : null;
      resizeObserver?.observe(canvas);
      draw();
      return () => {
        resizeObserver?.disconnect();
        if (rafId) cancelAnimationFrame(rafId);
      };
    }, [notes, transpose, isPlaying, getPlaybackMs, pausedMs, geometries, cOctaves, startMidi, endMidi, lookaheadMs]);

    return (
      <div
        className="flex-1 min-h-[100px] flex flex-col rounded-t-2xl px-3 pt-2.5 pb-0 border border-b-0 overflow-hidden"
        style={{
          background: '#0e1017',
          borderColor: 'var(--md-outline-variant)',
        }}
      >
        <div className="w-full flex-1 min-h-0 relative">
          <canvas ref={canvasRef} className="w-full h-full block rounded-t-xl" />
        </div>
      </div>
    );
  }
);
