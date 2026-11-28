// A Solid 2.0 adapter for TanStack Virtual's framework-agnostic core.
// @tanstack/solid-virtual 3.13 imports `createComputed` and `solid-js/store`,
// both removed in Solid 2.0, so it cannot load; this is its job in ~30 lines.
import { createEffect, createSignal, onSettled } from "solid-js";
import { Virtualizer, elementScroll, observeElementOffset, observeElementRect, type VirtualItem } from "@tanstack/virtual-core";

export function createVirtualizer(o: {
  count: () => number; scroller: () => HTMLElement | null; size: number; overscan: number;
}) {
  const [items, setItems] = createSignal<VirtualItem[]>([], { equals: false });
  const [total, setTotal] = createSignal(0);
  const sync = (v: Virtualizer<HTMLElement, Element>) => { setItems(v.getVirtualItems()); setTotal(v.getTotalSize()); };
  const v = new Virtualizer<HTMLElement, Element>({
    count: 0, overscan: o.overscan, estimateSize: () => o.size,
    getScrollElement: () => o.scroller(), scrollToFn: elementScroll,
    observeElementRect, observeElementOffset, onChange: (inst) => sync(inst),
  });
  onSettled(() => {
    const cleanup = v._didMount();
    v._willUpdate();
    sync(v);
    return cleanup;
  });
  createEffect(o.count, (count) => {
    v.setOptions({ ...v.options, count });
    v._willUpdate();
    sync(v);
  });
  return { items, total, scrollToIndex: (i: number) => v.scrollToIndex(i, { align: "auto" }), virtualizer: v };
}
