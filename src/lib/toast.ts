import { create } from 'zustand';

interface ToastItem {
  id: number;
  text: string;
  kind: 'info' | 'error';
}

interface ToastState {
  items: ToastItem[];
  push: (text: string, kind?: ToastItem['kind']) => void;
  remove: (id: number) => void;
}

let seq = 0;

export const useToastStore = create<ToastState>((set, get) => ({
  items: [],
  push: (text, kind = 'info') => {
    const id = ++seq;
    set({ items: [...get().items, { id, text, kind }] });
    window.setTimeout(() => get().remove(id), 4200);
  },
  remove: (id) => set({ items: get().items.filter((t) => t.id !== id) }),
}));

export function toast(text: string): void {
  useToastStore.getState().push(text);
}

export function toastError(text: string): void {
  useToastStore.getState().push(text, 'error');
}
