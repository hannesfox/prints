import { type RefObject, useEffect } from "react";
import { useUiStore } from "@/store/ui";

const STEP = 60; // Pixel Mausrad pro Spalte

/** Strg/Cmd + Mausrad (bzw. Trackpad-Pinch) ändert die Spaltenzahl. */
export function useWheelZoom(ref: RefObject<HTMLElement | null>) {
  useEffect(() => {
    const el = ref.current;
    if (!el) return;
    let acc = 0;
    const onWheel = (e: WheelEvent) => {
      if (!e.ctrlKey && !e.metaKey) return;
      e.preventDefault();
      acc += e.deltaY;
      if (Math.abs(acc) < STEP) return;
      const { columns, setColumns } = useUiStore.getState();
      // Hineinzoomen (Rad nach oben) = größere Kacheln = weniger Spalten
      setColumns(columns + (acc > 0 ? 1 : -1));
      acc = 0;
    };
    el.addEventListener("wheel", onWheel, { passive: false });
    return () => el.removeEventListener("wheel", onWheel);
  }, [ref]);
}
