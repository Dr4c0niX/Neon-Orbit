import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import React from 'react';
import { render, fireEvent, act } from '@testing-library/react';

vi.mock('three', () => {
  const mockFn = vi.fn;
  class MockVector2 {
    constructor(x = 0, y = 0) { this.x = x; this.y = y; }
  }
  class MockVector3 {
    constructor(x = 0, y = 0, z = 0) { this.x = x; this.y = y; this.z = z; }
    multiply() { return this; }
    add() { return this; }
  }
  class MockVector4 {
    constructor(x = 0, y = 0, z = 0, w = 0) { this.x = x; this.y = y; this.z = z; this.w = w; }
  }
  class MockColor { constructor() { this.r = 1; this.g = 1; this.b = 1; } }
  class MockWebGLRenderer {
    constructor() {
      this.domElement = document.createElement('canvas');
      this.domElement.style = {};
    }
    setSize() {}
    setPixelRatio() {}
    dispose() {}
  }
  class MockScene {
    constructor() { this.fog = null; this.background = null; }
    add() {}
    clear() {}
  }
  class MockPerspectiveCamera {
    constructor() { this.position = { x: 0, y: 0, z: 0 }; this.aspect = 1; this.fov = 90; }
    lookAt() {}
    updateProjectionMatrix() {}
  }
  class MockClock {
    constructor() { this.elapsedTime = 0; }
    getDelta() { return 0.016; }
  }
  class MockFog { constructor() { this.color = new MockColor(); this.near = 0; this.far = 100; } }
  class MockPlaneGeometry {}
  class MockTubeGeometry {}
  class MockLineCurve3 {}
  class MockInstancedBufferGeometry { copy() { return this; } setAttribute() {} }
  class MockInstancedBufferAttribute {}
  class MockShaderMaterial { constructor() { this.uniforms = {}; } }
  class MockMesh {
    constructor() {
      this.position = { x: 0, y: 0, z: 0, setX: () => {} };
      this.rotation = { x: 0, y: 0, z: 0 };
      this.frustumCulled = true;
      this.material = { uniforms: { uTime: { value: 0 } } };
    }
  }
  class MockLoadingManager {
    constructor(callback) { setTimeout(callback, 0); }
    itemStart() {}
    itemEnd() {}
  }
  return {
    WebGLRenderer: MockWebGLRenderer,
    Scene: MockScene,
    PerspectiveCamera: MockPerspectiveCamera,
    Clock: MockClock,
    Vector2: MockVector2,
    Vector3: MockVector3,
    Vector4: MockVector4,
    Color: MockColor,
    Fog: MockFog,
    PlaneGeometry: MockPlaneGeometry,
    TubeGeometry: MockTubeGeometry,
    LineCurve3: MockLineCurve3,
    InstancedBufferGeometry: MockInstancedBufferGeometry,
    InstancedBufferAttribute: MockInstancedBufferAttribute,
    ShaderMaterial: MockShaderMaterial,
    Mesh: MockMesh,
    LoadingManager: MockLoadingManager,
    DoubleSide: 2,
    ShaderChunk: { fog_pars_fragment: '', fog_fragment: '', fog_pars_vertex: '', fog_vertex: '' }
  };
});

vi.mock('postprocessing', () => ({
  EffectComposer: class { addPass() {} render() {} dispose() {} setSize() {} },
  RenderPass: class {},
  EffectPass: class {},
  BloomEffect: class {},
  SMAAEffect: class { static searchImageDataURL = 'data:image/png;base64,test'; static areaImageDataURL = 'data:image/png;base64,test'; },
  SMAAPreset: { MEDIUM: 1 }
}));

import Hyperspeed from './Hyperspeed';

describe('Hyperspeed Component', () => {
  let originalRequestAnimationFrame;

  beforeEach(() => {
    vi.clearAllMocks();
    vi.useFakeTimers();
    originalRequestAnimationFrame = global.requestAnimationFrame;
    global.requestAnimationFrame = () => 1;
    Object.defineProperty(window, 'innerWidth', { value: 1920, writable: true });
    Object.defineProperty(window, 'innerHeight', { value: 1080, writable: true });
    Object.defineProperty(window, 'devicePixelRatio', { value: 1, writable: true });
  });

  afterEach(() => {
    global.requestAnimationFrame = originalRequestAnimationFrame;
    vi.useRealTimers();
  });

  it('renders the container div', () => {
    render(<Hyperspeed />);
    expect(document.getElementById('lights')).toBeInTheDocument();
  });

  it('applies correct classes to container', () => {
    render(<Hyperspeed />);
    const container = document.getElementById('lights');
    expect(container).toHaveClass('w-full');
    expect(container).toHaveClass('h-full');
  });

  it('renders with default effect options', () => {
    render(<Hyperspeed />);
    expect(document.getElementById('lights')).toBeInTheDocument();
  });

  it('cleans up on unmount', () => {
    const { unmount } = render(<Hyperspeed />);
    act(() => { vi.runAllTimers(); });
    unmount();
  });

  it('handles mouse events', () => {
    render(<Hyperspeed />);
    const container = document.getElementById('lights');
    act(() => { vi.runAllTimers(); });
    fireEvent.mouseDown(container);
    fireEvent.mouseUp(container);
    fireEvent.mouseOut(container);
  });

  it('handles touch events', () => {
    render(<Hyperspeed />);
    const container = document.getElementById('lights');
    act(() => { vi.runAllTimers(); });
    fireEvent.touchStart(container);
    fireEvent.touchEnd(container);
    fireEvent.touchCancel(container);
  });

});
