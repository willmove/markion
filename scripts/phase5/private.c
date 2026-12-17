// Sample the app's mapped private resident pages, separately from phys_footprint.
// Build with clang -O2 -Wall private.c -o private on macOS.
#include <errno.h>
#include <inttypes.h>
#include <libproc.h>
#include <stdio.h>
#include <stdlib.h>
#include <sys/proc_info.h>
#include <unistd.h>

int main(int argc, char **argv) {
    int pid = argc == 2 ? atoi(argv[1]) : 0;
    if (pid <= 0) return 1;
    uint64_t address = 0, pages = 0, regions = 0;
    for (;;) {
        struct proc_regioninfo info;
        int size = proc_pidinfo(pid, PROC_PIDREGIONINFO, address, &info, sizeof(info));
        if (size != sizeof(info)) {
            if (size == 0 && regions && (errno == EINVAL || errno == ESRCH)) break;
            perror("proc_pidinfo");
            return 1;
        }
        uint64_t next = info.pri_address + info.pri_size;
        if (next <= address) return 1;
        pages += info.pri_private_pages_resident;
        regions++;
        address = next;
    }
    printf("%" PRIu64 ",%" PRIu64 "\n", regions, pages * getpagesize());
    return 0;
}
