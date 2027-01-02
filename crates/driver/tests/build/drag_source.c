/* A program that files are dragged from, for dropped_files.rs: it offers TYPE and TEXT to the
 * window at (X, Y) of the screen by version 5 of the XDND protocol, drops them there when the
 * window takes them, and prints how it went. It offers three other types first, as file managers
 * do, so that a window has to read the whole list.
 *
 * It is C because Baryon offers no such call, and declares what it uses of Xlib itself, so that a
 * machine needs the library alone. */

#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>

typedef unsigned long Id;
typedef struct Display Display;
typedef union {
    int type;
    struct {
        int type; unsigned long serial; int sent; Display *display;
        Id window, message; int format; long data[5];
    } client;
    struct {
        int type; unsigned long serial; int sent; Display *display;
        Id owner, requestor, selection, target, property, time;
    } request;
    struct {
        int type; unsigned long serial; int sent; Display *display;
        Id requestor, selection, target, property, time;
    } answer;
    long room[24];
} Event;

Display *XOpenDisplay(const char *);
Id XDefaultRootWindow(Display *);
Id XInternAtom(Display *, const char *, int);
Id XCreateSimpleWindow(Display *, Id, int, int, unsigned, unsigned, unsigned, Id, Id);
int XSetSelectionOwner(Display *, Id, Id, Id);
int XChangeProperty(Display *, Id, Id, Id, int, int, const unsigned char *, int);
int XTranslateCoordinates(Display *, Id, Id, int, int, int *, int *, Id *);
int XSendEvent(Display *, Id, int, long, Event *);
int XNextEvent(Display *, Event *);

static Display *display;
static Id source, target;

/* The number of `name`. */
static Id named(const char *name) { return XInternAtom(display, name, 0); }

/* Sends the target the message `name` with what follows the source's number. */
static void tell(const char *name, long a, long b, long c, long d) {
    Event event = {.client = {.type = 33, .window = target, .message = named(name), .format = 32,
                              .data = {(long)source, a, b, c, d}}};
    XSendEvent(display, target, 0, 0, &event);
}

/* Waits for the message `name` and gives its second number. Hands over `text` meanwhile. */
static long heard(const char *name, Id type, const char *text) {
    for (;;) {
        Event event;
        XNextEvent(display, &event);
        if (event.type == 33 && event.client.message == named(name)) return event.client.data[1];
        if (event.type != 30) continue;
        Event answer = {.answer = {.type = 31, .requestor = event.request.requestor,
                                   .selection = event.request.selection,
                                   .target = event.request.target, .time = event.request.time}};
        if (event.request.target == type) {
            answer.answer.property = event.request.property;
            XChangeProperty(display, event.request.requestor, event.request.property, type, 8, 0,
                            (const unsigned char *)text, (int)strlen(text));
        }
        XSendEvent(display, event.request.requestor, 0, 0, &answer);
    }
}

int main(int count, char **words) {
    alarm(20);
    display = count == 5 ? XOpenDisplay(0) : 0;
    if (!display) return 2;
    int x = atoi(words[1]), y = atoi(words[2]), inside_x, inside_y;
    Id root = XDefaultRootWindow(display), type = named(words[3]);
    Id types[] = {named("a/first"), named("a/second"), named("a/third"), type};
    source = XCreateSimpleWindow(display, root, 0, 0, 1, 1, 0, 0, 0);
    XTranslateCoordinates(display, root, root, x, y, &inside_x, &inside_y, &target);
    XSetSelectionOwner(display, named("XdndSelection"), source, 0);
    XChangeProperty(display, source, named("XdndTypeList"), 4, 32, 0, (unsigned char *)types, 4);
    tell("XdndEnter", 5L << 24 | 1, (long)types[0], (long)types[1], (long)types[2]);
    tell("XdndPosition", 0, (long)x << 16 | y, 0, (long)named("XdndActionCopy"));
    if (!(heard("XdndStatus", type, words[4]) & 1)) {
        tell("XdndLeave", 0, 0, 0, 0);
        XTranslateCoordinates(display, root, root, 0, 0, &inside_x, &inside_y, &target);
        puts("not taken");
        return 0;
    }
    tell("XdndDrop", 0, 0, 0, 0);
    puts(heard("XdndFinished", type, words[4]) & 1 ? "dropped" : "given up");
    return 0;
}
