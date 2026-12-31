declare global {
  interface Window { navSlide?: Promise<void> | null }
}
// Drawing waits for the nav's slide from the page before, which it would make stutter. Loading does not.
export const slideEnd = async (): Promise<void> => { await window.navSlide; };
