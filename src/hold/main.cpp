// SPDX-License-Identifier: AGPL-3.0-only
// havit-hold: fare düğmelerini (BTN_*) gerçek "basılı tutma" ile klavye tuşlarına/kombinasyonlarına çevirir.
// Fare firmware'i klavye tuşu atamalarını yalnızca tek vuruş olarak çalıştırır; bu yardımcı düğmenin
// basılı kalma süresini aynen tuşa aktarır (kısa basış = kısa basış, tutma = tutma).
// Ayarlar ~/.config/havit-ms963wb/hold.ini dosyasındadır ("<BTN kodu>=<KEY kodu>,<KEY kodu>"), uygulama
// tarafından yazılır ve değiştiğinde burada kendiliğinden yeniden okunur. Ayar boşsa fare yakalanmaz.
// Yalnızca Linux çekirdeği evdev/uinput arayüzünü kullanır (Qt gerektirmez).
#include <dirent.h>
#include <fcntl.h>
#include <linux/input.h>
#include <linux/uinput.h>
#include <poll.h>
#include <sys/ioctl.h>
#include <sys/stat.h>
#include <unistd.h>

#include <cerrno>
#include <csignal>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <fstream>
#include <map>
#include <sstream>
#include <string>
#include <vector>

namespace {

volatile sig_atomic_t g_stop = 0;
void onSignal(int) { g_stop = 1; }

using HoldMap = std::map<int, std::vector<int>>;

std::string configPath() {
    if (const char* x = getenv("XDG_CONFIG_HOME"); x && *x) return std::string(x) + "/havit-ms963wb/hold.ini";
    const char* home = getenv("HOME");
    return std::string(home ? home : ".") + "/.config/havit-ms963wb/hold.ini";
}

time_t fileMtime(const std::string& path) {
    struct stat st{};
    return stat(path.c_str(), &st) == 0 ? st.st_mtime : 0;
}

HoldMap loadConfig(const std::string& path) {
    HoldMap map;
    std::ifstream in(path);
    std::string line;
    while (std::getline(in, line)) {
        const auto eq = line.find('=');
        if (eq == std::string::npos) continue;
        const int btn = atoi(line.substr(0, eq).c_str());
        std::vector<int> keys;
        std::stringstream ss(line.substr(eq + 1));
        std::string tok;
        while (std::getline(ss, tok, ',')) {
            if (const int k = atoi(tok.c_str()); k > 0 && k < KEY_MAX) keys.push_back(k);
        }
        if (btn > 0 && !keys.empty()) map[btn] = keys;
    }
    return map;
}

bool testBit(const unsigned long* arr, int bit) {
    return (arr[bit / (8 * sizeof(long))] >> (bit % (8 * sizeof(long)))) & 1UL;
}

std::string findDevice(const std::string& wantedName) {
    DIR* d = opendir("/dev/input");
    if (!d) return {};
    std::string found;
    while (auto* e = readdir(d)) {
        if (strncmp(e->d_name, "event", 5) != 0) continue;
        // Ad sysfs'ten okunur: düğümü açma yetkisi olmasa da fare bulunur ve hata doğru bildirilir.
        std::ifstream nameFile(std::string("/sys/class/input/") + e->d_name + "/device/name");
        std::string name;
        std::getline(nameFile, name);
        if (name == wantedName) { found = std::string("/dev/input/") + e->d_name; break; }
    }
    closedir(d);
    return found;
}

void emit(int ufd, int type, int code, int value) {
    input_event ev{};
    ev.type = static_cast<__u16>(type);
    ev.code = static_cast<__u16>(code);
    ev.value = value;
    if (write(ufd, &ev, sizeof(ev)) < 0 && errno != EAGAIN) perror("uinput write");
}

// Kaynak aygıtın yeteneklerini kopyalayan, ayrıca tüm Linux klavye tuşlarını bildiren sanal aygıt.
int createVirtualDevice(int in, const char* name) {
    const int ufd = open("/dev/uinput", O_WRONLY | O_NONBLOCK);
    if (ufd < 0) { perror("/dev/uinput"); return -1; }

    unsigned long evBits[(EV_MAX / (8 * sizeof(long))) + 1] = {};
    ioctl(in, EVIOCGBIT(0, sizeof(evBits)), evBits);
    for (int t = 1; t < EV_MAX; ++t) {
        if (!testBit(evBits, t) || t == EV_SYN) continue;
        ioctl(ufd, UI_SET_EVBIT, t);
        unsigned long bits[(KEY_MAX / (8 * sizeof(long))) + 1] = {};
        ioctl(in, EVIOCGBIT(t, sizeof(bits)), bits);
        const int maxCode = (t == EV_KEY) ? KEY_MAX : (t == EV_REL) ? REL_MAX : (t == EV_MSC) ? MSC_MAX : 0;
        for (int c = 0; c < maxCode; ++c) {
            if (!testBit(bits, c)) continue;
            if (t == EV_KEY) ioctl(ufd, UI_SET_KEYBIT, c);
            else if (t == EV_REL) ioctl(ufd, UI_SET_RELBIT, c);
            else if (t == EV_MSC) ioctl(ufd, UI_SET_MSCBIT, c);
        }
    }
    ioctl(ufd, UI_SET_EVBIT, EV_KEY);
    for (int k = 1; k < 249; ++k) ioctl(ufd, UI_SET_KEYBIT, k);  // sıradan klavye tuşları

    uinput_setup us{};
    us.id.bustype = BUS_VIRTUAL; us.id.vendor = 0x248a; us.id.product = 0xffff; us.id.version = 1;
    strncpy(us.name, name, UINPUT_MAX_NAME_SIZE - 1);
    if (ioctl(ufd, UI_DEV_SETUP, &us) < 0 || ioctl(ufd, UI_DEV_CREATE) < 0) {
        perror("uinput setup");
        close(ufd);
        return -1;
    }
    return ufd;
}

void releaseAll(int ufd, std::map<int, bool>& heldKeys) {
    for (auto& [key, down] : heldKeys) {
        if (down) { emit(ufd, EV_KEY, key, 0); emit(ufd, EV_SYN, SYN_REPORT, 0); down = false; }
    }
}

}  // namespace

int main(int argc, char** argv) {
    std::string devName = "Telink MS963WB Mouse";
    std::string cfg = configPath();
    // --bounce-middle: yalnızca orta tuş bounce filtresi (atama yok, her zaman yakalar).
    // Ayrı bir servis olarak çalışır; açıksa atama servisi --dev "havit-bounce virtual mouse" ile ona bağlanır.
    bool bounceOnly = false;
    for (int i = 1; i < argc; ++i) {
        if (!strcmp(argv[i], "--dev") && i + 1 < argc) devName = argv[++i];
        else if (!strcmp(argv[i], "--config") && i + 1 < argc) cfg = argv[++i];
        else if (!strcmp(argv[i], "--bounce-middle")) bounceOnly = true;
        else { fprintf(stderr, "kullanım: %s [--dev ADI] [--config DOSYA] [--bounce-middle]\n", argv[0]); return 2; }
    }
    const char* virtualName = bounceOnly ? "havit-bounce virtual mouse" : "havit-hold virtual mouse";
    signal(SIGINT, onSignal);
    signal(SIGTERM, onSignal);

    int in = -1;
    int ufd = -1;
    bool grabbed = false;
    HoldMap map;
    time_t cfgTime = -1;
    std::map<int, bool> heldKeys;
    // Orta tuş bounce filtresi: bırakmadan kısa süre sonra gelen sahte basış ve onun bırakması yok sayılır.
    // Ölçüm: sahte aralıklar 4-29 ms; gerçek aralıklar ≥40 ms. Eşik 40 ms (yalnızca orta tuş).
    constexpr int64_t kMiddleBounceUs = 40000;
    int64_t lastMidUpUs = -1;
    bool midSuppressed = false;

    while (!g_stop) {
        if (!bounceOnly) {
            if (const time_t mt = fileMtime(cfg); mt != cfgTime) {
                cfgTime = mt;
                if (ufd >= 0) releaseAll(ufd, heldKeys);
                map = loadConfig(cfg);
                fprintf(stderr, "havit-hold: %zu düğme ataması yüklendi\n", map.size());
            }
        }

        // Yakalama yalnızca atama varken yapılır (bounce modunda her zaman); yoksa fare sistemin kontrolünde kalır.
        if (map.empty() && !bounceOnly) {
            if (grabbed && in >= 0) { ioctl(in, EVIOCGRAB, 0); grabbed = false; }
            usleep(500 * 1000);
            continue;
        }

        if (in < 0) {
            const std::string path = findDevice(devName);
            // O_NONBLOCK: olaylar bitince read() EAGAIN ile döner; aksi halde bir sonraki fare olayına
            // kadar bloklanır ve SIGTERM/SIGINT ile kapanmaz.
            in = path.empty() ? -1 : open(path.c_str(), O_RDONLY | O_NONBLOCK);
            if (in < 0) {  // fare takılı değil / yetki yok: tekrar dene
                static int lastErr = 0;
                const int err = path.empty() ? ENODEV : errno;
                if (err != lastErr) {
                    lastErr = err;
                    if (err == ENODEV) fprintf(stderr, "havit-hold: fare bulunamadı, bekleniyor\n");
                    else fprintf(stderr, "havit-hold: fare açılamadı (%s): %s — udev kuralı kurulu mu?\n",
                                 path.c_str(), strerror(err));
                }
                usleep(2000 * 1000);
                continue;
            }
        }
        if (ufd < 0) {
            ufd = createVirtualDevice(in, virtualName);
            if (ufd < 0) { close(in); in = -1; usleep(2000 * 1000); continue; }
        }
        if (!grabbed) {
            if (ioctl(in, EVIOCGRAB, 1) < 0) { perror("EVIOCGRAB"); close(in); in = -1; usleep(2000 * 1000); continue; }
            grabbed = true;
        }

        pollfd pfd{in, POLLIN, 0};
        if (poll(&pfd, 1, 500) <= 0) continue;
        input_event ev;
        ssize_t n;
        while ((n = read(in, &ev, sizeof(ev))) == static_cast<ssize_t>(sizeof(ev))) {
            if (ev.type == EV_KEY && ev.code == BTN_MIDDLE) {
                const int64_t nowUs = static_cast<int64_t>(ev.time.tv_sec) * 1000000 + ev.time.tv_usec;
                if (ev.value == 1) {
                    if (lastMidUpUs >= 0 && nowUs - lastMidUpUs < kMiddleBounceUs) {
                        midSuppressed = true;  // sahte basış: düşür, bırakması da düşecek
                        continue;
                    }
                    midSuppressed = false;
                } else if (ev.value == 0) {
                    if (midSuppressed) { midSuppressed = false; continue; }  // sahte basışın bırakması
                    lastMidUpUs = nowUs;
                }
            }
            if (ev.type == EV_KEY) {
                if (const auto it = map.find(ev.code); it != map.end()) {
                    if (ev.value == 2) continue;  // otomatik tekrar: tuşun tekrarını sistem üretir
                    const auto& keys = it->second;
                    if (ev.value == 1) {
                        for (int k : keys) { emit(ufd, EV_KEY, k, 1); heldKeys[k] = true; }
                    } else {
                        for (auto k = keys.rbegin(); k != keys.rend(); ++k) { emit(ufd, EV_KEY, *k, 0); heldKeys[*k] = false; }
                    }
                    emit(ufd, EV_SYN, SYN_REPORT, 0);
                    continue;
                }
            }
            emit(ufd, ev.type, ev.code, ev.value);
        }
        if (n < 0 && errno != EAGAIN && errno != EINTR) {  // fare çıkarıldı
            releaseAll(ufd, heldKeys);
            close(in); in = -1; grabbed = false;
            ioctl(ufd, UI_DEV_DESTROY); close(ufd); ufd = -1;
        }
    }

    if (ufd >= 0) releaseAll(ufd, heldKeys);
    if (in >= 0) { ioctl(in, EVIOCGRAB, 0); close(in); }
    if (ufd >= 0) { ioctl(ufd, UI_DEV_DESTROY); close(ufd); }
    return 0;
}
