import { act, renderHook } from '@testing-library/react';
import { expect, it, vi } from 'vitest';
import { useThemeScheduler } from './useThemeScheduler';
import { useThemeStore } from './themeStore';

it('responds to OS dark mode after startup, and an explicit theme remains explicit', () => {
  let listener: ((event: MediaQueryListEvent) => void) | undefined;
  const spy = vi.spyOn(window,'matchMedia').mockImplementation(query => ({
    media: query, matches:false, addEventListener: (_type:string, cb: (event:MediaQueryListEvent)=>void) => {listener=cb;},
  }) as MediaQueryList);
  try {
    const {result} = renderHook(()=>useThemeScheduler());
    expect(result.current).toBe('netease-light');
    act(()=>listener?.({matches:true} as MediaQueryListEvent));
    expect(result.current).toBe('netease-dark');
    act(()=>useThemeStore.setState({enableThemeScheduler:false,theme:'latte'}));
    act(()=>listener?.({matches:false} as MediaQueryListEvent));
    expect(result.current).toBe('latte');
  } finally { spy.mockRestore(); }
});
