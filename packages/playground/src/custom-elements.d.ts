type StrataNativeElementProps = {
  children?: unknown;
  className?: string;
  key?: string | number;
  [attribute: string]: unknown;
};

declare module '@lynx-js/react/jsx-runtime' {
  namespace JSX {
    interface IntrinsicElements {
      'linear-gradient': StrataNativeElementProps;
      'strata-blur': StrataNativeElementProps;
      'strata-camera': StrataNativeElementProps;
      'strata-checkbox': StrataNativeElementProps;
      'strata-dom': StrataNativeElementProps;
      'strata-gl': StrataNativeElementProps;
      'strata-glass-effect': StrataNativeElementProps;
      'strata-image': StrataNativeElementProps;
      'strata-mesh-gradient': StrataNativeElementProps;
      'strata-symbols': StrataNativeElementProps;
      'strata-ui-button': StrataNativeElementProps;
      'strata-video': StrataNativeElementProps;
      'strata-widget-card': StrataNativeElementProps;
    }
  }
}

export {};
