#include "engine.h"
#ifndef _WIN32_WINNT
#define _WIN32_WINNT 0x0600  // QueryFullProcessImageNameW (Windows Vista+)
#endif
#include <windows.h>
#include <string.h>
#include <stdio.h>
#include <string>
#include <psapi.h>

extern "C" {
    typedef LONG NTSTATUS;
    typedef enum _SYS_INFO_CLASS { SysFileCache = 21, SysMemList = 80, SysRegRec = 155, SysCombine = 130 } SYS_INFO_CLASS;
    typedef enum _MEM_CMD { EmptyWS = 2, FlushMod = 3, PurgeStandby = 4, PurgeLowPrio = 5 } MEM_CMD;
    typedef struct _FILECACHE_INFO { SIZE_T cs, ps; ULONG pfc; SIZE_T mi, ma; SIZE_T csit, psit; ULONG trpc, fl; } FILECACHE_INFO;
    typedef struct _COMBINE_INFO { SIZE_T hc, pc; ULONG fl; } COMBINE_INFO;
    #define ST_OK ((NTSTATUS)0L)
    #define ST_NS ((NTSTATUS)0xC00000BBL)
    #define ST_IC ((NTSTATUS)0xC0000003L)
}

static thread_local char g_err[4096] = {0};
static int g_ok = 0, g_try = 0;
static unsigned int g_auto_threshold = 0;
static BOOL g_auto_running = FALSE;
static volatile LONG g_clean_lock = 0;
static HANDLE g_auto_thread = NULL;

static wchar_t g_user_exclusions[32][64] = {0};
static int g_user_excl_count = 0;

static void sa_log(const char* message) {
    WCHAR base[MAX_PATH] = {0};
    DWORD n = GetEnvironmentVariableW(L"LOCALAPPDATA", base, MAX_PATH);
    if (n == 0 || n >= MAX_PATH) {
        n = GetTempPathW(MAX_PATH, base);
        if (n == 0 || n >= MAX_PATH) return;
    }
    WCHAR dir[MAX_PATH] = {0};
    _snwprintf(dir, MAX_PATH - 1, L"%s\\SA Cleaner\\logs", base);
    CreateDirectoryW((std::wstring(base) + L"\\SA Cleaner").c_str(), NULL);
    CreateDirectoryW(dir, NULL);
    WCHAR path[MAX_PATH] = {0};
    _snwprintf(path, MAX_PATH - 1, L"%s\\sa-cleaner.log", dir);
    WIN32_FILE_ATTRIBUTE_DATA attrs;
    if (GetFileAttributesExW(path, GetFileExInfoStandard, &attrs)) {
        ULONGLONG bytes = (static_cast<ULONGLONG>(attrs.nFileSizeHigh) << 32) | attrs.nFileSizeLow;
        if (bytes > 5ULL * 1024 * 1024) {
            WCHAR old_path[MAX_PATH] = {0};
            _snwprintf(old_path, MAX_PATH - 1, L"%s\\sa-cleaner.log.old", dir);
            MoveFileExW(path, old_path, MOVEFILE_REPLACE_EXISTING);
        }
    }
    HANDLE file = CreateFileW(path, FILE_APPEND_DATA, FILE_SHARE_READ | FILE_SHARE_WRITE,
                              NULL, OPEN_ALWAYS, FILE_ATTRIBUTE_NORMAL, NULL);
    if (file == INVALID_HANDLE_VALUE) return;
    SYSTEMTIME st; GetLocalTime(&st);
    char line[2048];
    int len = snprintf(line, sizeof(line), "%04u-%02u-%02u %02u:%02u:%02u | %s\r\n",
        st.wYear, st.wMonth, st.wDay, st.wHour, st.wMinute, st.wSecond,
        message ? message : "(empty log entry)");
    if (len > 0) {
        DWORD written = 0;
        WriteFile(file, line, (DWORD)((len < (int)sizeof(line)) ? len : (int)sizeof(line)-1), &written, NULL);
    }
    CloseHandle(file);
}

static const wchar_t* g_builtin_exclusions[] = {
    L"explorer.exe", L"csrss.exe", L"lsass.exe", L"services.exe", 
    L"svchost.exe", L"winlogon.exe", L"smss.exe", L"fontdrvhost.exe",
    L"dwm.exe", L"memory_compression"
};

static BOOL is_adm() {
    BOOL e = FALSE; HANDLE t = NULL;
    if (OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &t)) {
        TOKEN_ELEVATION v; DWORD s = sizeof(v);
        if (GetTokenInformation(t, TokenElevation, &v, sizeof(v), &s)) e = v.TokenIsElevated;
        CloseHandle(t);
    }
    return e;
}

static BOOL en_priv(LPCWSTR p) {
    HANDLE t; TOKEN_PRIVILEGES tp; LUID u;
    if (!OpenProcessToken(GetCurrentProcess(), TOKEN_ADJUST_PRIVILEGES|TOKEN_QUERY, &t)) return FALSE;
    if (!LookupPrivilegeValueW(NULL, p, &u)) { CloseHandle(t); return FALSE; }
    tp.PrivilegeCount = 1; tp.Privileges[0].Luid = u; tp.Privileges[0].Attributes = SE_PRIVILEGE_ENABLED;
    AdjustTokenPrivileges(t, FALSE, &tp, sizeof(tp), NULL, NULL);
    BOOL r = GetLastError() != ERROR_NOT_ALL_ASSIGNED;
    CloseHandle(t); return r;
}

static int flush_vols() {
    int flushed = 0;
    WCHAR d[256];
    if (GetLogicalDriveStringsW(256, d)) {
        WCHAR* p = d;
        while (*p) {
            if (GetDriveTypeW(p) == DRIVE_FIXED) {
                WCHAR v[7] = { L'\\', L'\\', L'.', L'\\', L'X', L':', 0 };
                v[4] = p[0];
                HANDLE h = CreateFileW(v, GENERIC_READ|GENERIC_WRITE, FILE_SHARE_READ|FILE_SHARE_WRITE, NULL, OPEN_EXISTING, 0, NULL);
                if (h != INVALID_HANDLE_VALUE) { if (FlushFileBuffers(h)) ++flushed; CloseHandle(h); }
            }
            p += wcslen(p)+1;
        }
    }
    return flushed;
}

static void os_ver(DWORD* ma, DWORD* mi) {
    *ma=*mi=0; OSVERSIONINFOEXW o; memset(&o,0,sizeof(o)); o.dwOSVersionInfoSize=sizeof(o);
    typedef LONG (WINAPI *RGV)(POSVERSIONINFOEXW);
    HMODULE m = GetModuleHandleW(L"ntdll.dll");
    if (m) { RGV f=(RGV)(void*)GetProcAddress(m,"RtlGetVersion"); if(f) f(&o); }
    *ma=o.dwMajorVersion; *mi=o.dwMinorVersion;
}

typedef NTSTATUS (WINAPI *NtSetSysInfoPtr)(SYS_INFO_CLASS, PVOID, ULONG);
typedef NTSTATUS (WINAPI *NtQuerySysInfoPtr)(SYS_INFO_CLASS, PVOID, ULONG, PULONG);

static inline NTSTATUS DoNtSetSysInfo(SYS_INFO_CLASS c, PVOID i, ULONG l) {
    static NtSetSysInfoPtr pNtSetSysInfo = NULL;
    if (!pNtSetSysInfo) {
        HMODULE hNtdll = GetModuleHandleW(L"ntdll.dll");
        if (hNtdll) pNtSetSysInfo = (NtSetSysInfoPtr)(void*)GetProcAddress(hNtdll, "NtSetSystemInformation");
    }
    if (!pNtSetSysInfo) return ST_NS;
    return pNtSetSysInfo(c, i, l);
}

static inline NTSTATUS DoNtQuerySysInfo(SYS_INFO_CLASS c, PVOID i, ULONG l, PULONG r) {
    static NtQuerySysInfoPtr pNtQuerySysInfo = NULL;
    if (!pNtQuerySysInfo) {
        HMODULE hNtdll = GetModuleHandleW(L"ntdll.dll");
        if (hNtdll) pNtQuerySysInfo = (NtQuerySysInfoPtr)(void*)GetProcAddress(hNtdll, "NtQuerySystemInformation");
    }
    if (!pNtQuerySysInfo) return ST_NS;
    return pNtQuerySysInfo(c, i, l, r);
}

static BOOL is_process_running(const wchar_t* name) {
    DWORD procs[2048], needed;
    if (!EnumProcesses(procs, sizeof(procs), &needed)) return FALSE;
    DWORD count = needed / sizeof(DWORD);
    for (DWORD i = 0; i < count; i++) {
        if (procs[i] == 0) continue;
        HANDLE h = OpenProcess(PROCESS_QUERY_INFORMATION | PROCESS_VM_READ, FALSE, procs[i]);
        if (h) {
            WCHAR pname[MAX_PATH] = {0};
            DWORD size = MAX_PATH;
            if (QueryFullProcessImageNameW(h, 0, pname, &size)) {
                wchar_t* base = wcsrchr(pname, L'\\');
                if (base) base++;
                else base = pname;
                if (_wcsicmp(base, name) == 0) { CloseHandle(h); return TRUE; }
            }
            CloseHandle(h);
        }
    }
    return FALSE;
}

void sa_add_exclusion(const char* name) {
    if (g_user_excl_count >= 32) return;
    mbstowcs(g_user_exclusions[g_user_excl_count], name, 63);
    g_user_excl_count++;
}

void sa_remove_exclusion(const char* name) {
    wchar_t wname[64];
    mbstowcs(wname, name, 63);
    for (int i = 0; i < g_user_excl_count; i++) {
        if (_wcsicmp(g_user_exclusions[i], wname) == 0) {
            for (int j = i; j < g_user_excl_count - 1; j++) {
                wcscpy(g_user_exclusions[j], g_user_exclusions[j+1]);
            }
            g_user_excl_count--;
            return;
        }
    }
}

int sa_is_excluded(const char* name) {
    wchar_t wname[64];
    mbstowcs(wname, name, 63);
    for (size_t i = 0; i < sizeof(g_builtin_exclusions)/sizeof(g_builtin_exclusions[0]); i++) {
        if (_wcsicmp(g_builtin_exclusions[i], wname) == 0) return 1;
    }
    for (int i = 0; i < g_user_excl_count; i++) {
        if (_wcsicmp(g_user_exclusions[i], wname) == 0) return 1;
    }
    return 0;
}

void sa_get_exclusions(char* buf, int len) {
    buf[0] = 0;
    int pos = 0;
    for (int i = 0; i < g_user_excl_count; i++) {
        char temp[128];
        wcstombs(temp, g_user_exclusions[i], 127);
        int l = (int)strlen(temp);
        if (pos + l + 3 >= len) break;
        if (pos > 0) { buf[pos++] = ','; buf[pos++] = ' '; }
        strcpy(buf + pos, temp);
        pos += l;
    }
    buf[pos] = 0;
}

int sa_check_excluded(void) {
    for (size_t i = 0; i < sizeof(g_builtin_exclusions)/sizeof(g_builtin_exclusions[0]); i++) {
        if (is_process_running(g_builtin_exclusions[i])) return 1;
    }
    for (int i = 0; i < g_user_excl_count; i++) {
        if (is_process_running(g_user_exclusions[i])) return 1;
    }
    return 0;
}

unsigned long long sa_estimate_clean(unsigned int mask) {
    unsigned long long est = 0;
    if (mask & 0x01) est += 150ULL * 1024 * 1024;
    if (mask & 0x02) est += 400ULL * 1024 * 1024;
    if (mask & 0x04) est += 300ULL * 1024 * 1024;
    if (mask & 0x08) est += 800ULL * 1024 * 1024;
    if (mask & 0x10) est += 200ULL * 1024 * 1024;
    if (mask & 0x20) est += 100ULL * 1024 * 1024;
    if (mask & 0x40) est += 50ULL * 1024 * 1024;
    if (mask & 0x80) est += 0;
    return est;
}

static DWORD WINAPI clean_ws_thread(LPVOID lpParam) {
    (void)lpParam;
    MEM_CMD cmd = EmptyWS;
    return (DWORD)DoNtSetSysInfo(SysMemList, &cmd, sizeof(cmd));
}
static DWORD WINAPI clean_cache_thread(LPVOID lpParam) {
    (void)lpParam;
    FILECACHE_INFO fc; memset(&fc,0,sizeof(fc));
    fc.mi = 0;
    fc.ma = static_cast<SIZE_T>(~static_cast<SIZE_T>(0));
    return (DWORD)DoNtSetSysInfo(SysFileCache, &fc, sizeof(fc));
}
static DWORD WINAPI clean_mod_thread(LPVOID lpParam) {
    (void)lpParam;
    MEM_CMD cmd = FlushMod;
    return (DWORD)DoNtSetSysInfo(SysMemList, &cmd, sizeof(cmd));
}
static DWORD WINAPI clean_standby_thread(LPVOID lpParam) {
    (void)lpParam;
    MEM_CMD cmd = PurgeStandby;
    return (DWORD)DoNtSetSysInfo(SysMemList, &cmd, sizeof(cmd));
}
static DWORD WINAPI clean_prio0_thread(LPVOID lpParam) {
    (void)lpParam;
    MEM_CMD cmd = PurgeLowPrio;
    return (DWORD)DoNtSetSysInfo(SysMemList, &cmd, sizeof(cmd));
}
static DWORD WINAPI clean_registry_thread(LPVOID lpParam) {
    (void)lpParam;
    return (DWORD)DoNtSetSysInfo(SysRegRec, NULL, 0);
}
static DWORD WINAPI clean_combine_thread(LPVOID lpParam) {
    (void)lpParam;
    COMBINE_INFO ci; memset(&ci,0,sizeof(ci));
    return (DWORD)DoNtSetSysInfo(SysCombine, &ci, sizeof(ci));
}

int sa_clean(unsigned int mask) {
    if (!mask) {
        strcpy(g_err, "Nothing selected.");
        sa_log("CLEAN rejected: no operations selected");
        return 0;
    }
    if (InterlockedCompareExchange(&g_clean_lock, 1, 0) != 0) {
        sa_log("CLEAN skipped: another clean operation is already running");
        return -2;
    }

    g_err[0] = 0;
    g_ok = g_try = 0;
    ULONGLONG clean_started = GetTickCount64();
    int skipped = 0;
    int failed = 0;
    char line[256];
    snprintf(line, sizeof(line), "CLEAN started: mask=0x%02X; mode=single-pass, sequential", mask);
    sa_log(line);

    if (!is_adm()) {
        strcpy(g_err, "Administrator permission is required for selected system operations.");
        sa_log("CLEAN failed: administrator permission required");
        InterlockedExchange(&g_clean_lock, 0);
        return -1;
    }

    // Enable only the privileges required by the selected memory operations.
    en_priv(L"SeProfileSingleProcessPrivilege");
    en_priv(L"SeIncreaseQuotaPrivilege");
    en_priv(L"SeDebugPrivilege");

    unsigned long long total_before = 0, used_before = 0, free_before = 0;
    sa_get_mem(&total_before, &used_before, &free_before);
    snprintf(line, sizeof(line), "MEMORY before: total=%llu MB used=%llu MB available=%llu MB",
        total_before / (1024ULL*1024), used_before / (1024ULL*1024), free_before / (1024ULL*1024));
    sa_log(line);

    // Each operation runs on the caller's background worker, one at a time.
    // This avoids competing kernel memory-management calls and keeps the UI responsive.
    // Per-operation timing and available-memory deltas are recorded for diagnosis.
    #define RUN_MEMORY_OP(bit, fn, label) do { \
        if (mask & (bit)) { \
            ++g_try; \
            unsigned long long op_total0=0, op_used0=0, op_free0=0; \
            unsigned long long op_total1=0, op_used1=0, op_free1=0; \
            sa_get_mem(&op_total0, &op_used0, &op_free0); \
            ULONGLONG started = GetTickCount64(); \
            DWORD raw_status = (fn)(NULL); \
            ULONGLONG elapsed = GetTickCount64() - started; \
            sa_get_mem(&op_total1, &op_used1, &op_free1); \
            LONG status = (LONG)raw_status; \
            long long delta_mb = ((long long)op_free1 - (long long)op_free0) / (1024LL*1024LL); \
            const char* outcome = "FAILED"; \
            if (status == ST_NS || status == ST_IC) { outcome = "SKIPPED"; ++skipped; --g_try; } \
            else if (status >= 0) { outcome = "SUCCESS"; ++g_ok; } \
            else { ++failed; } \
            snprintf(line, sizeof(line), "  %s: %s (NTSTATUS=0x%08lX, duration=%llu ms, available_RAM_delta=%+lld MB)", \
                (label), outcome, (unsigned long)raw_status, (unsigned long long)elapsed, delta_mb); \
            sa_log(line); \
        } \
    } while (0)

    RUN_MEMORY_OP(0x01, clean_ws_thread, "Working-set trim");
    RUN_MEMORY_OP(0x02, clean_cache_thread, "System file-cache trim");
    RUN_MEMORY_OP(0x04, clean_prio0_thread, "Low-priority standby purge");
    RUN_MEMORY_OP(0x08, clean_standby_thread, "Standby-list purge");
    RUN_MEMORY_OP(0x10, clean_mod_thread, "Modified-page flush");
    RUN_MEMORY_OP(0x20, clean_combine_thread, "Memory-page combining");
    #undef RUN_MEMORY_OP

    // Registry reclamation and raw-volume FlushFileBuffers are deliberately not
    // invoked: they are not dependable RAM-cleaning operations and can stall I/O.
    if (mask & 0x40) {
        ++skipped;
        sa_log("  Registry reclamation: SKIPPED (disabled; undocumented system operation can stall Windows)");
    }
    if (mask & 0x80) {
        ++skipped;
        sa_log("  Fixed-volume flush: SKIPPED (not a RAM-cleaning operation; may block disk I/O)");
    }

    unsigned long long total_after=0, used_after=0, free_after=0;
    sa_get_mem(&total_after, &used_after, &free_after);
    long long total_delta_mb = ((long long)free_after - (long long)free_before) / (1024LL*1024LL);
    snprintf(line, sizeof(line), "MEMORY after: total=%llu MB used=%llu MB available=%llu MB; observed_available_delta=%+lld MB",
        total_after / (1024ULL*1024ULL), used_after / (1024ULL*1024ULL), free_after / (1024ULL*1024ULL), total_delta_mb);
    sa_log(line);

    snprintf(g_err, sizeof(g_err),
        "Completed one sequential pass: %d successful, %d failed, %d skipped. Observed available RAM change: %+lld MB.",
        g_ok, failed, skipped, total_delta_mb);
    ULONGLONG clean_elapsed = GetTickCount64() - clean_started;
    snprintf(line, sizeof(line), "CLEAN finished: %d successful, %d failed, %d skipped; 1 pass; total_duration=%llu ms; observed_available_delta=%+lld MB",
        g_ok, failed, skipped, (unsigned long long)clean_elapsed, total_delta_mb);
    sa_log(line);
    InterlockedExchange(&g_clean_lock, 0);
    return failed;
}

void sa_get_err(char* b, unsigned int l) { if(!l)return; strncpy(b,g_err,l-1); b[l-1]=0; }

void sa_get_mem(unsigned long long* t, unsigned long long* u, unsigned long long* f) {
    MEMORYSTATUSEX m; m.dwLength=sizeof(m);
    if (GlobalMemoryStatusEx(&m)) { *t=m.ullTotalPhys; *f=m.ullAvailPhys; *u=m.ullTotalPhys-m.ullAvailPhys; }
    else { *t=*u=*f=0; }
}

int sa_is_admin(void) { return is_adm() ? 1 : 0; }

void sa_uac_restart(void) {
    WCHAR path[MAX_PATH];
    if (GetModuleFileNameW(NULL, path, MAX_PATH)) {
        SHELLEXECUTEINFOW sei;
        memset(&sei, 0, sizeof(sei));
        sei.cbSize = sizeof(sei);
        sei.lpVerb = L"runas";
        sei.lpFile = path;
        sei.lpParameters = L"";
        sei.nShow = SW_SHOW;
        ShellExecuteExW(&sei);
    }
}

void sa_set_priority_low(void) {
    SetPriorityClass(GetCurrentProcess(), BELOW_NORMAL_PRIORITY_CLASS);
}

static DWORD WINAPI AutoCleanThread(LPVOID lpParam) {
    (void)lpParam;
    BOOL armed = TRUE;
    DWORD last_run = 0;
    const DWORD cooldown_ms = 45000;
    const unsigned int rearm_margin = 8;
    while (g_auto_running) {
        for (int i = 0; i < 10 && g_auto_running; ++i) Sleep(100);
        if (!g_auto_running || !g_auto_threshold) continue;
        unsigned long long t=0, u=0, f=0;
        sa_get_mem(&t, &u, &f);
        if (!t) continue;
        unsigned int used_pct = (unsigned int)(u * 100 / t);
        DWORD now = GetTickCount();
        if (!armed && used_pct + rearm_margin <= g_auto_threshold) armed = TRUE;
        if (armed && used_pct >= g_auto_threshold &&
            (last_run == 0 || (DWORD)(now - last_run) >= cooldown_ms)) {
            // Run the cleaner away from the UI thread; sa_clean itself has a
            // global interlock so manual and automatic requests cannot overlap.
            sa_log("AUTO-CLEAN threshold reached; starting safe clean (mask=0x07)");
            if (sa_clean(0x07) != -2) {
                last_run = now;
                armed = FALSE;
            }
        }
    }
    return 0;
}

void sa_set_auto_threshold(unsigned int percent) {
    g_auto_threshold = percent;
    char line[128];
    snprintf(line, sizeof(line), "AUTO-CLEAN threshold set to %u%%", percent);
    sa_log(line);
    if (percent > 0 && !g_auto_running) {
        g_auto_running = TRUE;
        g_auto_thread = CreateThread(NULL, 0, AutoCleanThread, NULL, 0, NULL);
    } else if (percent == 0 && g_auto_running) {
        g_auto_running = FALSE;
        if (g_auto_thread) {
            WaitForSingleObject(g_auto_thread, 3000);
            CloseHandle(g_auto_thread);
            g_auto_thread = NULL;
        }
    }
}

void sa_stop_auto_clean(void) {
    sa_set_auto_threshold(0);
}
