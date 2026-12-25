import React from "react";
import {AbsoluteFill, interpolate, spring, useCurrentFrame, useVideoConfig} from "remotion";

export const Demo: React.FC = () => {
  const frame = useCurrentFrame();
  const {fps, durationInFrames} = useVideoConfig();

  const pop = spring({frame, fps, config: {damping: 12}});
  const y = interpolate(frame, [0, durationInFrames - 1], [150, -150]);
  const hue = interpolate(frame, [0, durationInFrames - 1], [210, 280]);
  const bar = (frame / (durationInFrames - 1)) * 100;

  return (
    <AbsoluteFill
      style={{
        background: `linear-gradient(180deg, hsl(${hue}, 70%, 22%), hsl(${hue + 40}, 75%, 10%))`,
        justifyContent: "center",
        alignItems: "center",
        fontFamily: "Arial, Helvetica, sans-serif",
        color: "white",
      }}
    >
      <div
        style={{
          width: 420,
          height: 420,
          borderRadius: "50%",
          background: `radial-gradient(circle at 35% 30%, hsl(${hue}, 90%, 75%), hsl(${hue}, 85%, 45%))`,
          transform: `translateY(${y}px) scale(${pop})`,
          boxShadow: "0 40px 120px rgba(0,0,0,0.45)",
        }}
      />
      <div style={{fontSize: 92, fontWeight: 800, marginTop: 150, textAlign: "center"}}>
        STUDIO RENDER
      </div>
      <div style={{fontSize: 52, opacity: 0.85, marginTop: 16}}>
        GitHub Actions gratis
      </div>
      <div style={{fontSize: 44, opacity: 0.7, marginTop: 60}}>
        Frame {frame + 1} / {durationInFrames}
      </div>
      <div
        style={{
          position: "absolute",
          bottom: 90,
          width: 760,
          height: 18,
          borderRadius: 9,
          background: "rgba(255,255,255,0.22)",
          overflow: "hidden",
        }}
      >
        <div style={{width: `${bar}%`, height: "100%", background: "white"}} />
      </div>
    </AbsoluteFill>
  );
};
