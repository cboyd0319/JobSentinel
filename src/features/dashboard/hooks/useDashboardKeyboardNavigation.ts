// Vim-style keyboard navigation and job actions for the dashboard job list.

import { useCallback, useEffect, useState, useRef } from "react";

interface UseKeyboardNavigationOptions<T> {
  items: T[];
  enabled?: boolean;
  onSelect?: (item: T, index: number) => void;
  onOpen?: (item: T, index: number) => void;
  onHide?: (item: T, index: number) => void;
  onBookmark?: (item: T, index: number) => void;
  onNotes?: (item: T, index: number) => void;
  onResearch?: (item: T, index: number) => void;
  onToggleSelect?: (item: T, index: number) => void;
  onFocusSearch?: () => void;
  onRefresh?: () => void;
  wrapAround?: boolean;
}

interface UseKeyboardNavigationResult {
  selectedIndex: number;
  setSelectedIndex: (index: number) => void;
  isKeyboardActive: boolean;
}

/**
 * Hook for vim-style keyboard navigation in lists
 *
 * Navigation:
 * - j/ArrowDown: move down
 * - k/ArrowUp: move up
 * - Home: go to first item
 * - End: go to last item
 * - Escape: clear selection
 *
 * Actions:
 * - o/Enter: open/select item
 * - h/Delete/Backspace: hide item
 * - b: toggle bookmark
 * - n: open notes
 * - c: research company
 * - x: toggle selection (for bulk operations)
 *
 * Global:
 * - /: focus search input
 * - r (no modifiers): refresh/reload jobs
 */
export function useDashboardKeyboardNavigation<T>({
  items,
  enabled = true,
  onSelect,
  onOpen,
  onHide,
  onBookmark,
  onNotes,
  onResearch,
  onToggleSelect,
  onFocusSearch,
  onRefresh,
  wrapAround = true,
}: UseKeyboardNavigationOptions<T>): UseKeyboardNavigationResult {
  const [selectedIndex, setSelectedIndex] = useState(-1);
  const [isKeyboardActive, setIsKeyboardActive] = useState(false);
  // Mirrors the latest selection so key handlers never run side effects inside state updaters.
  const selectedIndexRef = useRef(-1);
  const isKeyboardActiveRef = useRef(false);
  const selectIndex = useCallback((index: number) => {
    selectedIndexRef.current = index;
    setSelectedIndex(index);
  }, []);
  const setKeyboardActive = useCallback((active: boolean) => {
    isKeyboardActiveRef.current = active;
    setIsKeyboardActive(active);
  }, []);

  // Store items and callbacks in refs to avoid dependency array issues
  const itemsRef = useRef(items);
  const callbacksRef = useRef({ onSelect, onOpen, onHide, onBookmark, onNotes, onResearch, onToggleSelect, onFocusSearch, onRefresh });

  // Update refs when values change
  useEffect(() => {
    itemsRef.current = items;
  }, [items]);

  useEffect(() => {
    callbacksRef.current = { onSelect, onOpen, onHide, onBookmark, onNotes, onResearch, onToggleSelect, onFocusSearch, onRefresh };
  }, [onSelect, onOpen, onHide, onBookmark, onNotes, onResearch, onToggleSelect, onFocusSearch, onRefresh]);

  const handleKeyDown = useCallback(
    (event: KeyboardEvent) => {
      const currentItems = itemsRef.current;
      const {
        onSelect: selectCb,
        onOpen: openCb,
        onHide: hideCb,
        onBookmark: bookmarkCb,
        onNotes: notesCb,
        onResearch: researchCb,
        onToggleSelect: toggleSelectCb,
        onFocusSearch: focusSearchCb,
        onRefresh: refreshCb,
      } = callbacksRef.current;

      if (!enabled) return;

      // Ignore if focus is on an input element
      const target = event.target as HTMLElement;
      if (
        target.tagName === "INPUT" ||
        target.tagName === "TEXTAREA" ||
        target.tagName === "SELECT" ||
        target.isContentEditable
      ) {
        return;
      }

      const plainSlash =
        !event.metaKey &&
        !event.ctrlKey &&
        !event.altKey &&
        !event.shiftKey &&
        (event.key === "/" ||
          (event.key === "Unidentified" && event.code === "Slash"));

      if (plainSlash && focusSearchCb) {
        event.preventDefault();
        event.stopPropagation();
        focusSearchCb();
        return;
      }

      const noModifiers = !event.metaKey && !event.ctrlKey && !event.altKey;

      if (event.key === "r" && noModifiers && refreshCb) {
        event.preventDefault();
        event.stopPropagation();
        refreshCb();
        return;
      }

      if (!noModifiers || currentItems.length === 0) {
        return;
      }

      const lastIndex = currentItems.length - 1;
      const currentIndex = Math.min(selectedIndexRef.current, lastIndex);
      const currentItem = currentIndex >= 0 ? currentItems[currentIndex] : undefined;
      let handled = false;

      const moveTo = (index: number) => {
        event.preventDefault();
        handled = true;
        setKeyboardActive(true);
        selectIndex(index);
      };

      const actOnCurrent = (callback?: (item: T, index: number) => void) => {
        if (currentItem === undefined || !callback) return false;
        event.preventDefault();
        handled = true;
        callback(currentItem, currentIndex);
        return true;
      };

      switch (event.key) {
        case "j":
        case "ArrowDown":
          moveTo(
            currentIndex === -1 ? 0 : currentIndex < lastIndex ? currentIndex + 1 : wrapAround ? 0 : currentIndex,
          );
          break;

        case "k":
        case "ArrowUp":
          moveTo(
            currentIndex === -1 ? lastIndex : currentIndex > 0 ? currentIndex - 1 : wrapAround ? lastIndex : currentIndex,
          );
          break;

        case "o":
        case "Enter":
          actOnCurrent(openCb ?? selectCb);
          break;

        case "h":
        case "Delete":
        case "Backspace":
          // Move selection up when the last item is hidden
          if (actOnCurrent(hideCb) && currentIndex === lastIndex) {
            selectIndex(Math.max(0, lastIndex - 1));
          }
          break;

        case "Escape":
          if (currentIndex !== -1 || isKeyboardActiveRef.current) {
            event.preventDefault();
            handled = true;
          }
          setKeyboardActive(false);
          selectIndex(-1);
          break;

        case "Home":
          moveTo(0);
          break;

        case "End":
          moveTo(lastIndex);
          break;

        case "b":
          actOnCurrent(bookmarkCb);
          break;

        case "n":
          actOnCurrent(notesCb);
          break;

        case "c":
          actOnCurrent(researchCb);
          break;

        case "x":
          // Toggle selection for bulk operations
          actOnCurrent(toggleSelectCb);
          break;
      }

      // Only stop propagation for keys we actually handle
      if (handled) {
        event.stopPropagation();
      }
    },
    [enabled, wrapAround, selectIndex, setKeyboardActive]
  );

  // Mouse click deactivates keyboard mode
  const handleMouseDown = useCallback(() => {
    setKeyboardActive(false);
  }, [setKeyboardActive]);

  useEffect(() => {
    if (!enabled) return;

    document.addEventListener("keydown", handleKeyDown);
    document.addEventListener("mousedown", handleMouseDown);

    return () => {
      document.removeEventListener("keydown", handleKeyDown);
      document.removeEventListener("mousedown", handleMouseDown);
    };
  }, [enabled, handleKeyDown, handleMouseDown]);

  // Compute bounded selection index - avoids setState in effect
  const boundedSelectedIndex = items.length === 0
    ? -1
    : selectedIndex >= items.length
      ? items.length - 1
      : selectedIndex;

  return {
    selectedIndex: boundedSelectedIndex,
    setSelectedIndex: selectIndex,
    isKeyboardActive,
  };
}
