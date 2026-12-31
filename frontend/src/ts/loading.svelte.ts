let activeCount = $state(0);
let showLoader = $state(false);
let timer: ReturnType<typeof setTimeout> | undefined;

export const loadingState = {
  get active() {
    return activeCount > 0;
  },
  get visible() {
    return showLoader;
  },
  start() {
    if (activeCount === 0) {
      timer = setTimeout(() => {
        showLoader = true;
      }, 100);
    }
    activeCount++;
  },
  stop() {
    activeCount = Math.max(0, activeCount - 1);
    if (activeCount === 0) {
      clearTimeout(timer);
      timer = undefined;
      showLoader = false;
    }
  },
};
