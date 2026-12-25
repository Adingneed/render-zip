import React from "react";
import {Composition} from "remotion";
import {Demo} from "./Demo";

export const Root: React.FC = () => {
  return (
    <Composition
      id="Demo"
      component={Demo}
      durationInFrames={90}
      fps={30}
      width={1080}
      height={1920}
    />
  );
};
