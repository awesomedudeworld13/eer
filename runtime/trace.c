/* Traces: which calls led to a place in the program, and where they are in the source.
 *
 * The debug information of a program (DWARF) has a table with the source line of every instruction.
 * To save space, it is stored as instructions for a tiny machine that computes the rows one after
 * the other: see section 6.2 of https://dwarfstd.org/doc/DWARF5.pdf. Every C file has a table of its
 * own, called a unit.
 *
 * Another part describes the functions of each C file, as a tree of nodes. It says which calls the
 * compiler has replaced by the code of the called function. This is only read in the format of
 * version 4, which the flag -gdwarf-4 asks for: see https://dwarfstd.org/doc/DWARF4.pdf, chapter 7. */

#include "trace.h"

#ifdef EER_HAS_TRACES

#include <stdatomic.h>
#include <string.h>
#ifdef _WIN32
#include "windows.h"
#else
#include <elf.h>
#include <fcntl.h>
#include <sys/mman.h>
#include <sys/stat.h>
#include <unistd.h>
#endif

/* ----- return addresses ----- */

#ifdef _WIN32

/* Here the frame pointer leads nowhere. But every function has an entry in a table that says how to
 * get back to its caller. */
static void leave_function(CONTEXT *c) {
    DWORD64 base, frame;
    void *handler;
    RUNTIME_FUNCTION *f = RtlLookupFunctionEntry(c->Rip, &base, NULL);
    if (f) {
        RtlVirtualUnwind(UNW_FLAG_NHANDLER, base, c->Rip, f, c, &handler, &frame, NULL);
        return;
    }
    /* It stores nothing on the stack. */
    c->Rip = *(DWORD64 *) c->Rsp;
    c->Rsp += 8;
}

i32 eer_trace_from(const void *context, void **out, i32 max, const void *stack_low, const void *stack_high) {
    CONTEXT c = *(const CONTEXT *) context;
    i32 n = 0;
    while (n < max && c.Rip && c.Rsp >= (uintptr_t) stack_low && c.Rsp < (uintptr_t) stack_high) {
        out[n++] = (void *) c.Rip;
        leave_function(&c);
    }
    return n;
}

_Thread_local const void *eer_trace_start;

__attribute__((noinline)) i32 eer_trace_capture(void **out, i32 max, const void *stack_low, const void *stack_high) {
    CONTEXT here;
    const CONTEXT *start = eer_trace_start;
    eer_trace_start = NULL;
    if (!start) {
        RtlCaptureContext(&here);
        leave_function(&here);
        start = &here;
    }
    return eer_trace_from(start, out, max, stack_low, stack_high);
}

#else

/* The frame pointer points to a pair: the frame pointer of the caller and the return address. */
EER_INLINE i32 follow_frames(const void *frame, void **out, i32 max, const void *stack_low, const void *stack_high) {
    uintptr_t at = (uintptr_t) frame, low = (uintptr_t) stack_low, high = (uintptr_t) stack_high;
    i32 n = 0;
    while (n < max && at >= low && at < high && high - at >= 2 * sizeof(void *) && at % sizeof(void *) == 0) {
        void *const *pair = (void *const *) at;
        out[n++] = pair[1];
        low = at + 1; /* callers are further up */
        at = (uintptr_t) pair[0];
    }
    return n;
}

__attribute__((noinline)) i32 eer_trace_capture(void **out, i32 max, const void *stack_low, const void *stack_high) {
    return follow_frames(__builtin_frame_address(0), out, max, stack_low, stack_high);
}

i32 eer_trace_follow(const void *frame, void **out, i32 max, const void *stack_low, const void *stack_high) {
    return follow_frames(frame, out, max, stack_low, stack_high);
}

#endif

/* ----- reading ----- */

/* A part of the file that is being read. Nothing past its end is ever touched, even if the file is
 * damaged: what is missing there reads as 0. */
typedef struct DwarfBytes {
    const u8 *at, *end;
} DwarfBytes;

/* Cuts off the next `size` bytes. If there are fewer, the result is empty and nothing is left. */
static DwarfBytes dwarf_take(DwarfBytes *b, u64 size) {
    if (size > (u64) (b->end - b->at)) {
        b->at = b->end;
        size = 0;
    }
    b->at += size;
    return (DwarfBytes) {b->at - size, b->at};
}

static u64 dwarf_number(DwarfBytes *b, u32 size) {
    DwarfBytes part = dwarf_take(b, size);
    u64 v = 0;
    for (u32 shift = 0; part.at < part.end; shift += 8) v |= (u64) *part.at++ << shift;
    return v;
}

/* A number that takes one byte for every 7 bits. The highest bit of a byte says that more follow. */
static u64 dwarf_unsigned(DwarfBytes *b) {
    u64 v = 0;
    u8 byte = 0x80;
    for (u32 shift = 0; byte >= 0x80 && b->at < b->end; shift += 7) {
        byte = *b->at++;
        if (shift < 64) v |= (u64) (byte & 0x7F) << shift;
    }
    return v;
}

static i64 dwarf_signed(DwarfBytes *b) {
    const u8 *start = b->at;
    u64 v = dwarf_unsigned(b);
    u64 bits = 7 * (u64) (b->at - start);
    /* The highest bit that is stored is the sign. */
    if (bits > 0 && bits < 64 && v >> (bits - 1)) v |= ~(u64) 0 << bits;
    return (i64) v;
}

static const char *dwarf_text(DwarfBytes *b) {
    const u8 *zero = b->at < b->end ? memchr(b->at, 0, (size_t) (b->end - b->at)) : NULL;
    if (zero) return (const char *) dwarf_take(b, (u64) (zero + 1 - b->at)).at;
    b->at = b->end;
    return NULL;
}

static const char *dwarf_text_at(DwarfBytes section, u64 offset) {
    dwarf_take(&section, offset);
    return dwarf_text(&section);
}

/* ----- the program's file ----- */

#ifndef _WIN32
extern const Elf64_Ehdr __ehdr_start __attribute__((visibility("hidden"))); /* the start of the program in memory */

static const u8 *map_file(u64 *size) {
    int f = open("/proc/self/exe", O_RDONLY | O_CLOEXEC);
    struct stat info = {0};
    fstat(f, &info);
    *size = (u64) info.st_size;
    /* If one of these failed, the size is 0, and so this fails as well. */
    const u8 *file = mmap(NULL, (size_t) info.st_size, PROT_READ, MAP_PRIVATE, f, 0);
    close(f);
    return file == MAP_FAILED ? NULL : file;
}

static void unmap_file(const u8 *file, u64 size) { munmap((void *) file, (size_t) size); }
#else
extern const IMAGE_DOS_HEADER __ImageBase; /* the start of the program in memory */

static const u8 *map_file(u64 *size) {
    static WCHAR name[1 << 15]; /* several threads would write the same */
    if (!GetModuleFileNameW(NULL, name, 1 << 15)) return NULL;
    HANDLE f = CreateFileW(name, GENERIC_READ, FILE_SHARE_READ | FILE_SHARE_DELETE, NULL, OPEN_EXISTING, 0, NULL);
    if (f == INVALID_HANDLE_VALUE) return NULL;
    LARGE_INTEGER length = {0};
    GetFileSizeEx(f, &length);
    *size = (u64) length.QuadPart;
    HANDLE mapping = CreateFileMappingW(f, NULL, PAGE_READONLY, 0, 0, NULL);
    const u8 *file = mapping ? MapViewOfFile(mapping, FILE_MAP_READ, 0, 0, 0) : NULL;
    if (mapping) CloseHandle(mapping);
    CloseHandle(f);
    return file;
}

static void unmap_file(const u8 *file, u64 size) { UnmapViewOfFile(file); }
#endif

/* The file is mapped when it is first needed, and stays, because places point to the names in it. */
static DwarfBytes own_file(void) {
    static _Atomic(const u8 *) mapped;
    static _Atomic u64 mapped_size;
    const u8 *file = atomic_load(&mapped);
    if (!file) {
        u64 size = 0;
        const u8 *new = map_file(&size);
        if (!new) return (DwarfBytes) {0};
        atomic_store(&mapped_size, size);
        if (atomic_compare_exchange_strong(&mapped, &file, new)) file = new;
        else unmap_file(new, size); /* another thread was faster */
    }
    return (DwarfBytes) {file, file + atomic_load(&mapped_size)};
}

#ifndef _WIN32
/* How far the program was moved from the addresses that its file mentions. */
static u64 load_offset(DwarfBytes file) {
    const Elf64_Phdr *part = (const Elf64_Phdr *) ((const char *) &__ehdr_start + __ehdr_start.e_phoff);
    for (i32 i = 0; i < __ehdr_start.e_phnum; i++) {
        if (part[i].p_type == PT_LOAD && part[i].p_offset == 0) return (u64) &__ehdr_start - part[i].p_vaddr;
    }
    return 0;
}
#endif

typedef struct DwarfSections {
    DwarfBytes lines;             /* .debug_line */
    DwarfBytes line_texts, texts; /* .debug_line_str and .debug_str */
    DwarfBytes nodes;             /* .debug_info */
    DwarfBytes shapes;            /* .debug_abbrev */
    DwarfBytes ranges;            /* .debug_ranges */
    DwarfBytes symbols, symbol_names;
} DwarfSections;

/* Structures in a damaged file may not be aligned, so they are copied. */
static bool copy_from(DwarfBytes file, u64 offset, void *out, size_t size) {
    dwarf_take(&file, offset);
    DwarfBytes part = dwarf_take(&file, size);
    if (part.at == part.end) return false;
    memcpy(out, part.at, size);
    return true;
}

static DwarfBytes part_of_file(DwarfBytes file, u64 offset, u64 size) {
    dwarf_take(&file, offset);
    return dwarf_take(&file, size);
}

static void name_section(DwarfSections *found, const char *name, DwarfBytes content) {
    if (strcmp(name, ".debug_line") == 0) found->lines = content;
    else if (strcmp(name, ".debug_line_str") == 0) found->line_texts = content;
    else if (strcmp(name, ".debug_str") == 0) found->texts = content;
    else if (strcmp(name, ".debug_info") == 0) found->nodes = content;
    else if (strcmp(name, ".debug_abbrev") == 0) found->shapes = content;
    else if (strcmp(name, ".debug_ranges") == 0) found->ranges = content;
}

#ifdef _WIN32

/* Programs for Windows begin with one header for DOS and another for Windows, before the list of the
 * sections. After them comes a table of symbols, and then all names with more than 8 characters. */
static bool read_headers(DwarfBytes file, IMAGE_NT_HEADERS64 *out, u64 *sections) {
    IMAGE_DOS_HEADER dos;
    if (!copy_from(file, 0, &dos, sizeof dos) || !copy_from(file, (u64) dos.e_lfanew, out, sizeof *out)) return false;
    *sections = (u64) dos.e_lfanew + offsetof(IMAGE_NT_HEADERS64, OptionalHeader) + out->FileHeader.SizeOfOptionalHeader;
    return true;
}

static u64 load_offset(DwarfBytes file) {
    IMAGE_NT_HEADERS64 all;
    u64 sections;
    /* Windows changes this number in memory, but not in the file. */
    return read_headers(file, &all, &sections) ? (u64) &__ImageBase - all.OptionalHeader.ImageBase : 0;
}

static DwarfSections find_sections(DwarfBytes file) {
    DwarfBytes none = {file.end, file.end};
    DwarfSections found = {none, none, none, none, none, none, none, none};
    IMAGE_NT_HEADERS64 all;
    IMAGE_SECTION_HEADER header;
    u64 at;
    if (!read_headers(file, &all, &at)) return found;
    u64 size = (u64) all.FileHeader.NumberOfSymbols * sizeof(IMAGE_SYMBOL), symbols = all.FileHeader.PointerToSymbolTable;
    if (symbols) {
        found.symbols = part_of_file(file, symbols, size);
        found.symbol_names = part_of_file(file, symbols + size, (u64) (file.end - file.at) - symbols - size);
    }
    for (u32 i = 0; i < all.FileHeader.NumberOfSections; i++) {
        if (!copy_from(file, at + i * sizeof header, &header, sizeof header)) break;
        char name[9] = {0};
        memcpy(name, header.Name, 8);
        const char *full = name[0] == '/' ? dwarf_text_at(found.symbol_names, strtoul(name + 1, NULL, 10)) : name;
        u32 used = header.Misc.VirtualSize < header.SizeOfRawData ? header.Misc.VirtualSize : header.SizeOfRawData;
        if (full) name_section(&found, full, part_of_file(file, header.PointerToRawData, used));
    }
    return found;
}

#else

static DwarfBytes section_content(DwarfBytes file, const Elf64_Shdr *header) {
    return part_of_file(file, header->sh_offset, header->sh_size);
}

static DwarfSections find_sections(DwarfBytes file) {
    DwarfBytes none = {file.end, file.end};
    DwarfSections found = {none, none, none, none, none, none, none, none};
    Elf64_Ehdr elf;
    Elf64_Shdr header;
    if (!copy_from(file, 0, &elf, sizeof elf)) return found;
    if (!copy_from(file, elf.e_shoff + elf.e_shstrndx * sizeof header, &header, sizeof header)) return found;
    DwarfBytes names = section_content(file, &header);
    for (u32 i = 0; i < elf.e_shnum; i++) {
        if (!copy_from(file, elf.e_shoff + i * sizeof header, &header, sizeof header)) break;
        if (header.sh_type == SHT_SYMTAB) {
            found.symbols = section_content(file, &header);
            if (copy_from(file, elf.e_shoff + header.sh_link * sizeof header, &header, sizeof header)) {
                found.symbol_names = section_content(file, &header);
            }
            continue;
        }
        const char *name = dwarf_text_at(names, header.sh_name);
        if (!name || header.sh_flags & SHF_COMPRESSED) continue;
        name_section(&found, name, section_content(file, &header));
    }
    return found;
}

#endif

/* ----- units ----- */

typedef struct DwarfUnit {
    const DwarfSections *sections;
    u32 version;
    u32 offset_size;     /* bytes of an offset in another section */
    u32 step;            /* addresses are counted in steps of this size */
    i32 line_base;       /* special instructions, which add a row, move the line by at least this */
    u32 line_range;      /* and can move it by so many different amounts */
    u32 first_special;   /* the instructions before this are not special */
    DwarfBytes operands; /* how many operands each of those has, from the second one on */
    DwarfBytes names;    /* lists of directories and files */
    DwarfBytes program;
} DwarfUnit;

/* Cuts the next unit off the section. Returns false if it cannot be read. */
static bool next_unit(DwarfBytes *lines, DwarfUnit *u) {
    u->offset_size = 4;
    u64 size = dwarf_number(lines, 4);
    if (size == 0xFFFFFFFF) {
        u->offset_size = 8;
        size = dwarf_number(lines, 8);
    }
    DwarfBytes b = dwarf_take(lines, size);
    u->version = (u32) dwarf_number(&b, 2);
    if (u->version >= 5) dwarf_take(&b, 2); /* the sizes of addresses and segments */
    u->names = dwarf_take(&b, dwarf_number(&b, u->offset_size));
    u->program = b;
    u->step = (u32) dwarf_number(&u->names, 1);
    if (u->version >= 4) dwarf_take(&u->names, 1); /* only for processors with very long instructions */
    dwarf_take(&u->names, 1); /* whether rows are good places for breakpoints */
    u->line_base = (i8) dwarf_number(&u->names, 1);
    u->line_range = (u32) dwarf_number(&u->names, 1);
    u->first_special = (u32) dwarf_number(&u->names, 1);
    u->operands = dwarf_take(&u->names, (u64) u->first_special - 1);
    return u->version >= 2 && u->version <= 5 && u->line_range > 0 && u->names.at < u->names.end;
}

/* ----- names of files ----- */

enum { DW_LNCT_path = 1, DW_LNCT_directory_index = 2 };

enum {
    DW_FORM_addr = 0x01, DW_FORM_block2 = 0x03, DW_FORM_block4, DW_FORM_data2, DW_FORM_data4, DW_FORM_data8,
    DW_FORM_string, DW_FORM_block, DW_FORM_block1, DW_FORM_data1, DW_FORM_flag, DW_FORM_sdata, DW_FORM_strp,
    DW_FORM_udata, DW_FORM_ref_addr, DW_FORM_ref1, DW_FORM_ref2, DW_FORM_ref4, DW_FORM_ref8, DW_FORM_ref_udata,
    DW_FORM_sec_offset = 0x17, DW_FORM_exprloc, DW_FORM_flag_present, DW_FORM_data16 = 0x1E, DW_FORM_line_strp,
    DW_FORM_ref_sig8,
};

typedef struct DwarfName {
    const char *text;
    u64 directory;
} DwarfName;

/* A list of directories or files. Its entries have the same parts, which `formats` describes: pairs
 * of what a part means and how it is stored. */
typedef struct DwarfNames {
    DwarfBytes formats, rest;
    u64 left;
} DwarfNames;

/* Reads one part of an entry or node: a text or a number. Nothing is left if the form is unknown. */
static const char *read_form(const DwarfUnit *u, DwarfBytes *b, u64 form, u64 *number) {
    switch (form) {
        case DW_FORM_string: return dwarf_text(b);
        case DW_FORM_strp: return dwarf_text_at(u->sections->texts, dwarf_number(b, u->offset_size));
        case DW_FORM_line_strp: return dwarf_text_at(u->sections->line_texts, dwarf_number(b, u->offset_size));
        case DW_FORM_flag: case DW_FORM_ref1: case DW_FORM_data1: *number = dwarf_number(b, 1); break;
        case DW_FORM_ref2: case DW_FORM_data2: *number = dwarf_number(b, 2); break;
        case DW_FORM_ref4: case DW_FORM_data4: *number = dwarf_number(b, 4); break;
        case DW_FORM_addr: case DW_FORM_ref8: case DW_FORM_ref_sig8:
        case DW_FORM_data8: *number = dwarf_number(b, 8); break;
        case DW_FORM_ref_addr: case DW_FORM_sec_offset: *number = dwarf_number(b, u->offset_size); break;
        case DW_FORM_sdata: case DW_FORM_ref_udata: case DW_FORM_udata: *number = dwarf_unsigned(b); break;
        case DW_FORM_flag_present: break;
        case DW_FORM_data16: dwarf_take(b, 16); break;
        case DW_FORM_block1: dwarf_take(b, dwarf_number(b, 1)); break;
        case DW_FORM_block2: dwarf_take(b, dwarf_number(b, 2)); break;
        case DW_FORM_block4: dwarf_take(b, dwarf_number(b, 4)); break;
        case DW_FORM_exprloc: case DW_FORM_block: dwarf_take(b, dwarf_unsigned(b)); break;
        default: b->at = b->end;
    }
    return NULL;
}

static bool next_name(const DwarfUnit *u, DwarfNames *list, DwarfName *name) {
    *name = (DwarfName) {0};
    if (list->left == 0 || list->rest.at == list->rest.end || list->formats.at == list->formats.end) return false;
    list->left--;
    for (DwarfBytes formats = list->formats; formats.at < formats.end;) {
        u64 meaning = dwarf_unsigned(&formats), number = 0;
        const char *text = read_form(u, &list->rest, dwarf_unsigned(&formats), &number);
        if (meaning == DW_LNCT_directory_index) name->directory = number;
        if (meaning != DW_LNCT_path) continue;
        name->text = text;
        if (u->version < 5 && text && !*text) return false; /* which marks the end */
    }
    return true;
}

static DwarfName name_at(const DwarfUnit *u, DwarfNames list, u64 index) {
    /* Before version 5, the first entry has the number 1. */
    if (u->version < 5) index--;
    DwarfName name;
    while (next_name(u, &list, &name)) {
        if (index-- == 0) return name;
    }
    return (DwarfName) {0};
}

/* Starts to read a list. Only since version 5 there is a description of the entries. */
static DwarfNames open_names(const DwarfUnit *u, DwarfBytes b, const u8 *old_formats, u64 old_size) {
    if (u->version < 5) return (DwarfNames) {{old_formats, old_formats + old_size}, b, UINT64_MAX};
    DwarfNames list;
    u64 formats = dwarf_number(&b, 1);
    list.formats.at = b.at;
    for (u64 i = 0; i < 2 * formats; i++) dwarf_unsigned(&b);
    list.formats.end = b.at;
    list.left = dwarf_unsigned(&b);
    list.rest = b;
    return list;
}

static const char *without_directory(const char *file) {
    const char *slash = strrchr(file, '/');
    return slash ? slash + 1 : file;
}

static EerPlace find_place(const DwarfUnit *u, u64 file, u32 line) {
    static const u8 old_directory[] = {DW_LNCT_path, DW_FORM_string};
    static const u8 old_file[] = {
        DW_LNCT_path, DW_FORM_string, DW_LNCT_directory_index, DW_FORM_udata, 3, DW_FORM_udata, 4, DW_FORM_udata};
    DwarfNames directories = open_names(u, u->names, old_directory, sizeof old_directory);
    DwarfNames end = directories;
    DwarfName other;
    while (next_name(u, &end, &other)) {}
    DwarfNames files = open_names(u, end.rest, old_file, sizeof old_file);
    DwarfName name = name_at(u, files, file);
    EerPlace place = {name.text, (i32) line};
    if (!name.text) return place;
    /* The name may contain a part of the directory. */
    place.file = without_directory(name.text);
    while (next_name(u, &files, &other)) {
        if (!other.text || strcmp(without_directory(other.text), place.file) != 0) continue;
        if (other.directory == name.directory && strcmp(other.text, name.text) == 0) continue;
        place.file = name.text;
        place.directory = name.directory ? name_at(u, directories, name.directory).text : NULL;
        break;
    }
    return place;
}

/* ----- rows ----- */

typedef struct DwarfRow {
    u64 address, file;
    u32 line; /* 0 if the compiler does not know it */
} DwarfRow;

/* The instructions that matter here. */
enum {
    DW_LNS_extended, DW_LNS_copy, DW_LNS_advance_pc, DW_LNS_advance_line, DW_LNS_set_file,
    DW_LNS_const_add_pc = 8, DW_LNS_fixed_advance_pc,
};
enum { DW_LNE_end_sequence = 1, DW_LNE_set_address };

typedef enum DwarfStep { DWARF_NO_ROW, DWARF_ROW, DWARF_END } DwarfStep;

static DwarfStep run_extended(DwarfUnit *u, DwarfRow *row) {
    DwarfBytes b = dwarf_take(&u->program, dwarf_unsigned(&u->program));
    u64 operation = dwarf_number(&b, 1);
    if (operation == DW_LNE_end_sequence) return DWARF_END;
    if (operation == DW_LNE_set_address) row->address = dwarf_number(&b, 8);
    return DWARF_NO_ROW;
}

/* Runs one instruction, and tells whether it adds `row` to the table. */
static DwarfStep run_instruction(DwarfUnit *u, DwarfRow *row) {
    u32 code = *u->program.at++;
    if (code >= u->first_special) {
        code -= u->first_special;
        row->address += (u64) (code / u->line_range) * u->step;
        row->line += (u32) u->line_base + code % u->line_range;
        return DWARF_ROW;
    }
    switch (code) {
        case DW_LNS_extended: return run_extended(u, row);
        case DW_LNS_copy: return DWARF_ROW;
        case DW_LNS_advance_pc: row->address += dwarf_unsigned(&u->program) * u->step; break;
        case DW_LNS_advance_line: row->line += (u32) dwarf_signed(&u->program); break;
        case DW_LNS_set_file: row->file = dwarf_unsigned(&u->program); break;
        case DW_LNS_const_add_pc: row->address += (u64) ((255 - u->first_special) / u->line_range) * u->step; break;
        case DW_LNS_fixed_advance_pc: row->address += dwarf_number(&u->program, 2); break;
        default: /* columns and such */
            for (u32 i = 0; i < u->operands.at[code - 1]; i++) dwarf_unsigned(&u->program);
    }
    return DWARF_NO_ROW;
}

/* The call is just before the return address, whose highest bits are signed on some ARM processors. */
static u64 call_address(const void *return_address, u64 offset) {
    return ((u64) (uintptr_t) return_address << 16 >> 16) - offset - 1;
}

/* Looks for the addresses in the table of one unit. Each row is valid up to the address of the next.
 * The table consists of sequences: rows with rising addresses, which end with DWARF_END. */
static void search_unit(DwarfUnit *u, u64 offset, void *const *addresses, i32 count, EerPlaces *out) {
    static const DwarfRow first = {.file = 1, .line = 1};
    DwarfRow row = first, known = {0}; /* the last row that has a line */
    u64 start = 0;                     /* the address of the last row */
    bool inside = false;               /* there is such a row */
    bool dead = false;                 /* the linker removed this function: its address is 0 or -1 */
    while (u->program.at < u->program.end) {
        DwarfStep step = run_instruction(u, &row);
        if (step == DWARF_NO_ROW) continue;
        for (i32 i = 0; i < count && inside && !dead && known.line; i++) {
            u64 address = call_address(addresses[i], offset);
            if (address >= start && address < row.address) out[i][0] = find_place(u, known.file, known.line);
        }
        if (!inside) dead = row.address + 1 <= 1;
        inside = step == DWARF_ROW;
        start = row.address;
        if (row.line) known = row;
        if (step == DWARF_END) row = first, known.line = 0;
    }
}

/* ----- functions ----- */

enum { DW_TAG_compile_unit = 0x11, DW_TAG_inlined_subroutine = 0x1D };
enum {
    DW_AT_sibling = 0x01, DW_AT_name = 0x03, DW_AT_stmt_list = 0x10, DW_AT_low_pc, DW_AT_high_pc, DW_AT_abstract_origin = 0x31, DW_AT_ranges = 0x55, DW_AT_call_file = 0x58,
    DW_AT_call_line,
};

/* The attributes that matter here, with 0 for those that a node does not have. */
typedef struct DwarfNode {
    u64 tag;
    u64 low, high;     /* where its code starts and ends */
    u64 ranges;        /* or 1 + the place of a list of such pairs, if its code has several parts */
    u64 file, line;    /* the call that its code replaces */
    u64 origin;        /* the node of the function that this is a copy of */
    const char *name;
    u64 sibling, lines;
} DwarfNode;

/* The nodes of one C file. */
typedef struct DwarfTree {
    DwarfUnit unit;
    DwarfBytes nodes;
    const u8 *start;          /* references count from here */
    DwarfBytes shapes;
    const u8 *known[128];     /* where to find the first shapes */
    u64 base;                 /* added to the addresses of ranges */
} DwarfTree;

/* Cuts off one shape, which lists the attributes of a node: pairs of meaning and form, up to two zeros. */
static u64 next_shape(DwarfBytes *b, DwarfNode *node, DwarfBytes *parts) {
    u64 code = dwarf_unsigned(b);
    if (!code) return 0;
    node->tag = dwarf_unsigned(b);
    dwarf_take(b, 1); /* whether it has children */
    parts->at = b->at;
    u64 meaning, form;
    do {
        parts->end = b->at;
        meaning = dwarf_unsigned(b);
        form = dwarf_unsigned(b);
    } while (meaning || form);
    return code;
}

static bool find_shape(const DwarfTree *t, u64 code, DwarfNode *node, DwarfBytes *parts) {
    DwarfBytes b = t->shapes;
    if (code < 128 && t->known[code]) b.at = t->known[code];
    u64 found;
    while ((found = next_shape(&b, node, parts))) {
        if (found == code) return true;
    }
    return false;
}

/* Reads one node. A node without tag ends the list of children. */
static DwarfNode next_node(DwarfTree *t) {
    DwarfNode node = {0};
    DwarfBytes parts;
    u64 code = dwarf_unsigned(&t->nodes);
    if (!code) return node;
    if (!find_shape(t, code, &node, &parts)) {
        t->nodes.at = t->nodes.end;
        return (DwarfNode) {0};
    }
    while (parts.at < parts.end) {
        u64 meaning = dwarf_unsigned(&parts), form = dwarf_unsigned(&parts), number = 0;
        const char *text = read_form(&t->unit, &t->nodes, form, &number);
        switch (meaning) {
            case DW_AT_low_pc: node.low = number; break;
            case DW_AT_high_pc: node.high = form == DW_FORM_addr ? number : node.low + number; break;
            case DW_AT_ranges: node.ranges = 1 + number; break;
            case DW_AT_name: node.name = text; break;
            case DW_AT_abstract_origin: node.origin = number; break;
            case DW_AT_call_file: node.file = number; break;
            case DW_AT_call_line: node.line = number; break;
            case DW_AT_sibling: node.sibling = number; break;
            case DW_AT_stmt_list: node.lines = number; break;
        }
    }
    return node;
}

static bool node_contains(const DwarfTree *t, const DwarfNode *node, u64 address) {
    if (!node->ranges) return address >= node->low && address < node->high;
    DwarfBytes b = t->unit.sections->ranges;
    dwarf_take(&b, node->ranges - 1);
    u64 base = t->base;
    while (b.at < b.end) {
        u64 low = dwarf_number(&b, 8), high = dwarf_number(&b, 8);
        if (!low && !high) return false;
        if (low == UINT64_MAX) base = high;
        else if (address - base >= low && address - base < high) return true;
    }
    return false;
}

static const char *origin_name(const DwarfTree *t, u64 origin) {
    DwarfTree other = *t;
    if (!origin || origin >= (u64) (t->nodes.end - t->start)) return NULL;
    other.nodes.at = t->start + origin;
    return next_node(&other).name;
}

/* Adds the calls that were replaced. The nodes of outer calls come first. */
static void search_tree(DwarfTree *t, const DwarfUnit *names, u64 offset, void *const *addresses, i32 count, EerPlaces *out) {
    while (t->nodes.at < t->nodes.end) {
        DwarfNode node = next_node(t);
        bool is_known = node.high || node.ranges, matches = !is_known;
        for (i32 i = 0; i < count && is_known; i++) {
            if (!out[i][0].file || !node_contains(t, &node, call_address(addresses[i], offset))) continue;
            matches = true;
            if (node.tag != DW_TAG_inlined_subroutine) continue;
            memmove(out[i] + 2, out[i] + 1, (EER_PLACES - 3) * sizeof(EerPlace));
            out[i][1] = find_place(names, node.file, (u32) node.line);
            out[i][1].function = out[i][0].function;
            out[i][0].function = origin_name(t, node.origin);
        }
        /* What is inside of a function that does not matter does not matter either. */
        if (!matches && node.sibling > (u64) (t->nodes.at - t->start) && node.sibling < (u64) (t->nodes.end - t->start)) {
            t->nodes.at = t->start + node.sibling;
        }
    }
}

static void search_nodes(const DwarfSections *s, u64 offset, void *const *addresses, i32 count, EerPlaces *out) {
    for (DwarfBytes nodes = s->nodes; nodes.at < nodes.end;) {
        DwarfTree t = {.unit = {.sections = s, .offset_size = 4}, .start = nodes.at, .shapes = s->shapes};
        u64 size = dwarf_number(&nodes, 4);
        if (size == 0xFFFFFFFF) {
            t.unit.offset_size = 8;
            size = dwarf_number(&nodes, 8);
        }
        t.nodes = dwarf_take(&nodes, size);
        u64 version = dwarf_number(&t.nodes, 2);
        if (version < 2 || version > 4) continue;
        dwarf_take(&t.shapes, dwarf_number(&t.nodes, t.unit.offset_size));
        if (dwarf_number(&t.nodes, 1) != 8) continue; /* the size of addresses */
        DwarfNode node;
        DwarfBytes parts, b = t.shapes;
        for (const u8 *at = b.at; b.at < b.end; at = b.at) {
            u64 code = next_shape(&b, &node, &parts);
            if (!code) break;
            if (code < 128) t.known[code] = at;
        }
        node = next_node(&t);
        if (node.tag != DW_TAG_compile_unit) continue;
        t.base = node.low;
        DwarfUnit names = {.sections = s};
        DwarfBytes lines = s->lines;
        dwarf_take(&lines, node.lines);
        if (next_unit(&lines, &names)) search_tree(&t, &names, offset, addresses, count, out);
    }
}

/* Gives each place the name of the function whose code it is in, according to the linker. */
#ifdef _WIN32
static void find_functions(const DwarfSections *s, u64 offset, void *const *addresses, i32 count, EerPlaces *out) {
    /* The symbols only say where a function begins, so the last one before the address is right. */
    const char *start = (const char *) &__ImageBase;
    const IMAGE_NT_HEADERS64 *all = (const IMAGE_NT_HEADERS64 *) (start + __ImageBase.e_lfanew);
    const IMAGE_SECTION_HEADER *sections = IMAGE_FIRST_SECTION(all);
    u64 nearest[count];
    memset(nearest, 0, sizeof nearest);
    IMAGE_SYMBOL symbol;
    for (u64 at = 0; copy_from(s->symbols, at, &symbol, sizeof symbol); at += (1 + symbol.NumberOfAuxSymbols) * sizeof symbol) {
        if (!ISFCN(symbol.Type) || symbol.SectionNumber < 1 || symbol.SectionNumber > all->FileHeader.NumberOfSections) continue;
        u64 address = (u64) start + sections[symbol.SectionNumber - 1].VirtualAddress + symbol.Value;
        for (i32 i = 0; i < count; i++) {
            if (address > call_address(addresses[i], 0) || address <= nearest[i] || !out[i][0].file) continue;
            nearest[i] = address;
            /* Short names are in the table itself. The file stays in memory, so they can be used there. */
            const char *name = symbol.N.Name.Short ? (const char *) s->symbols.at + at : dwarf_text_at(s->symbol_names, symbol.N.Name.Long);
            out[i][0].function = name;
        }
    }
}
#else
static void find_functions(const DwarfSections *s, u64 offset, void *const *addresses, i32 count, EerPlaces *out) {
    Elf64_Sym symbol;
    for (u64 at = 0; copy_from(s->symbols, at, &symbol, sizeof symbol); at += sizeof symbol) {
        if (ELF64_ST_TYPE(symbol.st_info) != STT_FUNC) continue;
        for (i32 i = 0; i < count; i++) {
            if (call_address(addresses[i], offset) - symbol.st_value >= symbol.st_size) continue;
            out[i][0].function = dwarf_text_at(s->symbol_names, symbol.st_name);
        }
    }
}
#endif

static void find_in_sections(const DwarfSections *s, u64 offset, void *const *addresses, i32 count, EerPlaces *out) {
    DwarfUnit u = {.sections = s};
    for (DwarfBytes lines = s->lines; lines.at < lines.end;) {
        if (next_unit(&lines, &u)) search_unit(&u, offset, addresses, count, out);
    }
    find_functions(s, offset, addresses, count, out);
    search_nodes(s, offset, addresses, count, out);
}

void eer_trace_find(void *const *addresses, i32 count, EerPlaces *out) {
    memset(out, 0, (size_t) count * sizeof *out);
    DwarfBytes file = own_file();
#ifndef _WIN32
    /* The file could belong to a different program, such as the loader that runs this one. */
    if ((u64) (file.end - file.at) < sizeof __ehdr_start || memcmp(file.at, &__ehdr_start, sizeof __ehdr_start) != 0) return;
#endif
    DwarfSections sections = find_sections(file);
    find_in_sections(&sections, load_offset(file), addresses, count, out);
}

#else

i32 eer_trace_capture(void **out, i32 max, const void *stack_low, const void *stack_high) { return 0; }

i32 eer_trace_follow(const void *frame, void **out, i32 max, const void *stack_low, const void *stack_high) {
    return 0;
}

void eer_trace_find(void *const *addresses, i32 count, EerPlaces *out) {
    for (i32 i = 0; i < count; i++) out[i][0] = (EerPlace) {0};
}

#endif
