// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0
// The test is AlxcBTW's, of the Rattle Foundation, without the parts that test other things.
// Includes ../confine.c, so no Landlock is set up. Run by .github/workflows/x86-run-terminal.yml.
#include "../confine.c"
#include <asm/termios.h>  // struct winsize
#include <pthread.h>
#include <stdatomic.h>

static _Atomic int stop_workers;

// A descriptor that another thread turns into a terminal and back never gets that terminal
// resized or its output stopped: the calls are answered without asking Linux.
enum { SWAPPED = 100, RESIZES = 200000 };
static int swap_between[2];

static void *swap_worker(void *arg) {
  (void)arg;
  while (!atomic_load_explicit(&stop_workers, memory_order_relaxed))
    for (int i = 0; i < 2; i++)
      if (dup2(swap_between[i], SWAPPED) < 0) _exit(1);
  return NULL;
}

static int terminal_is_never_resized(void) {
  int master = posix_openpt(O_RDWR | O_NOCTTY);
  if (master < 0 || grantpt(master) != 0 || unlockpt(master) != 0) return 2;
  swap_between[0] = open("/dev/null", O_RDWR);
  swap_between[1] = open(ptsname(master), O_RDWR | O_NOCTTY);
  if (swap_between[0] < 0 || swap_between[1] < 0 || dup2(swap_between[0], SWAPPED) < 0) return 2;
  pthread_t swapper;
  if (pthread_create(&swapper, NULL, swap_worker, NULL) != 0) return 2;
  struct winsize asked = {7, 11, 0, 0}, found = {0};
  int bad = 0;
  for (int i = 0; i < RESIZES && !bad; i++) {
    long r = answer(SYS_ioctl, (long[6]){SWAPPED, TIOCSWINSZ, (long)&asked});
    bad = r != -EPERM && r != -ENOTTY;
    r = answer(SYS_ioctl, (long[6]){SWAPPED, TCXONC, TCOOFF});
    bad |= r != -EPERM && r != -ENOTTY;
    int discipline = 0;  // N_TTY, which Linux would take
    r = answer(SYS_ioctl, (long[6]){SWAPPED, TIOCSETD, (long)&discipline});
    bad |= r != -EPERM && r != -ENOTTY;
  }
  atomic_store_explicit(&stop_workers, 1, memory_order_relaxed);
  pthread_join(swapper, NULL);
  atomic_store_explicit(&stop_workers, 0, memory_order_relaxed);
  if (syscall(SYS_ioctl, swap_between[1], TIOCGWINSZ, &found) != 0) return 2;
  if (bad || found.ws_row == asked.ws_row) {
    fprintf(stderr, "FAIL: a swapped descriptor reached the terminal\n");
    return 1;
  }
  return 0;
}

int main(void) {
  int terminal_result = terminal_is_never_resized();
  if (terminal_result != 0) return terminal_result;
  puts("ok: no request for a terminal alone reached a swapped descriptor");
  return 0;
}
