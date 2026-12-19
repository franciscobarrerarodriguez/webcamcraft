#include <CoreFoundation/CoreFoundation.h>
#include <dlfcn.h>

#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <functional>
#include <list>
#include <memory>
#include <string>
#include <thread>
#include <vector>

class Device {
 public:
  enum AiWorkModeType : int {};
  enum AiTrackSpeedType : int {};
  enum DevStatus : int {};
  enum FovType : int {};
  enum ZoomRelativeType : int {};
  struct CameraStatus;
  struct PresetPosInfo;
  struct AiGimbalStateInfo;
  enum GetMethod : int {};

  int aiSetGimbalMotorAngleR(float, float, float);
  int aiSetGimbalSpeedCtrlR(double, double, double);
  int aiSetGimbalStop();
  int aiSetLimitedZoneTrackEnabledR(bool);
  int aiSetTrackSpeedTypeR(AiTrackSpeedType);
  int aiTrgGimbalPresetR(int);
  int aiGetGimbalStateR(AiGimbalStateInfo *, std::function<void(void *, const void *)>, void *, GetMethod);
  int aiSetCameraZoomRatioR(float, int);
  int cameraGetCameraStatusU(CameraStatus &);
  int cameraGetFaceAER(bool &);
  int cameraGetMirrorFlipR(int &);
  int cameraGetWdrListR(std::vector<int> &);
  int cameraGetWdrR(int &);
  int cameraSetFaceAER(int);
  int cameraSetImageFlipHorizonU(int);
  int cameraSetMirrorFlipR(int);
  int cameraSetWdrR(int);
  int cameraSetAiModeU(AiWorkModeType, int);
  int cameraSetDevRunStatusR(DevStatus);
  int cameraSetFovU(FovType);
  int cameraSetGestureControlU(bool, unsigned char, bool, unsigned short);
  int cameraSetZoomAbsoluteR(float, int);
};

class Devices {
 public:
  static Devices &get();
  std::list<std::shared_ptr<Device>> getDevList();
  void setDevChangedCallback(std::function<void(std::string, bool, void *)>, void *);
  void setEnableMdnsScan(bool);
};

using MarkFn = void (*)(const char *);
static MarkFn g_mark;

static void mark(const std::string &label) {
  if (g_mark) g_mark(label.c_str());
  std::printf("### %s\n", label.c_str());
  std::fflush(stdout);
}

static void pump(double seconds) { CFRunLoopRunInMode(kCFRunLoopDefaultMode, seconds, false); }

static void hexdump(const char *name, const unsigned char *p, size_t n) {
  std::printf("%s:", name);
  for (size_t i = 0; i < n; i++) std::printf("%s%02x", i % 32 == 0 ? "\n  " : " ", p[i]);
  std::printf("\n");
}

static void status(Device &dev, const std::string &why) {
  alignas(16) static unsigned char buf[4096];
  std::memset(buf, 0, sizeof buf);
  mark("status:" + why);
  int rc = dev.cameraGetCameraStatusU(*reinterpret_cast<Device::CameraStatus *>(buf));
  std::printf("cameraGetCameraStatusU rc=%d\n", rc);
  hexdump("CameraStatus[0..256]", buf, 256);
}

static int run(Device &dev, const std::vector<std::string> &args) {
  for (size_t i = 0; i < args.size(); i++) {
    const std::string &op = args[i];
    auto num = [&](size_t k) { return std::atof(args.at(i + k).c_str()); };
    if (op == "status") {
      status(dev, "explicit");
    } else if (op == "wait") {
      pump(num(1));
      i += 1;
    } else if (op == "aimode") {
      mark("cameraSetAiModeU(" + args[i + 1] + "," + args[i + 2] + ")");
      std::printf("rc=%d\n", dev.cameraSetAiModeU(Device::AiWorkModeType(int(num(1))), int(num(2))));
      i += 2;
    } else if (op == "fov") {
      mark("cameraSetFovU(" + args[i + 1] + ")");
      std::printf("rc=%d\n", dev.cameraSetFovU(Device::FovType(int(num(1)))));
      i += 1;
    } else if (op == "speed") {
      mark("aiSetTrackSpeedTypeR(" + args[i + 1] + ")");
      std::printf("rc=%d\n", dev.aiSetTrackSpeedTypeR(Device::AiTrackSpeedType(int(num(1)))));
      i += 1;
    } else if (op == "gimbal-speed") {
      mark("aiSetGimbalSpeedCtrlR(" + args[i + 1] + "," + args[i + 2] + "," + args[i + 3] + ")");
      std::printf("rc=%d\n", dev.aiSetGimbalSpeedCtrlR(num(1), num(2), num(3)));
      i += 3;
    } else if (op == "gimbal-stop") {
      mark("aiSetGimbalStop()");
      std::printf("rc=%d\n", dev.aiSetGimbalStop());
    } else if (op == "gimbal-angle") {
      mark("aiSetGimbalMotorAngleR(" + args[i + 1] + "," + args[i + 2] + "," + args[i + 3] + ")");
      std::printf("rc=%d\n", dev.aiSetGimbalMotorAngleR(float(num(1)), float(num(2)), float(num(3))));
      i += 3;
    } else if (op == "gimbal-state") {
      alignas(16) static unsigned char st[1024];
      std::memset(st, 0, sizeof st);
      mark("aiGetGimbalStateR(sync)");
      int rc = dev.aiGetGimbalStateR(reinterpret_cast<Device::AiGimbalStateInfo *>(st), nullptr, nullptr,
                                     Device::GetMethod(0));
      std::printf("rc=%d\n", rc);
      hexdump("AiGimbalStateInfo[0..64]", st, 64);
    } else if (op == "preset") {
      mark("aiTrgGimbalPresetR(" + args[i + 1] + ")");
      std::printf("rc=%d\n", dev.aiTrgGimbalPresetR(int(num(1))));
      i += 1;
    } else if (op == "zoom") {
      mark("cameraSetZoomAbsoluteR(" + args[i + 1] + "," + args[i + 2] + ")");
      std::printf("rc=%d\n", dev.cameraSetZoomAbsoluteR(float(num(1)), int(num(2))));
      i += 2;
    } else if (op == "zoom-ratio") {
      mark("aiSetCameraZoomRatioR(" + args[i + 1] + "," + args[i + 2] + ")");
      std::printf("rc=%d\n", dev.aiSetCameraZoomRatioR(float(num(1)), int(num(2))));
      i += 2;
    } else if (op == "zone") {
      mark("aiSetLimitedZoneTrackEnabledR(" + args[i + 1] + ")");
      std::printf("rc=%d\n", dev.aiSetLimitedZoneTrackEnabledR(num(1) != 0));
      i += 1;
    } else if (op == "run-status") {
      mark("cameraSetDevRunStatusR(" + args[i + 1] + ")");
      std::printf("rc=%d\n", dev.cameraSetDevRunStatusR(Device::DevStatus(int(num(1)))));
      i += 1;
    } else if (op == "gesture") {
      mark("cameraSetGestureControlU(" + args[i + 1] + "," + args[i + 2] + "," + args[i + 3] + "," + args[i + 4] + ")");
      std::printf("rc=%d\n", dev.cameraSetGestureControlU(num(1) != 0, (unsigned char)num(2), num(3) != 0,
                                                          (unsigned short)num(4)));
      i += 4;
    } else if (op == "wdr-get") {
      int v = -1;
      mark("cameraGetWdrR()");
      int rc = dev.cameraGetWdrR(v);
      std::printf("rc=%d wdr=%d\n", rc, v);
    } else if (op == "wdr-list") {
      std::vector<int> v;
      mark("cameraGetWdrListR()");
      int rc = dev.cameraGetWdrListR(v);
      std::printf("rc=%d wdr-list=", rc);
      for (int x : v) std::printf("%d ", x);
      std::printf("\n");
    } else if (op == "wdr") {
      mark("cameraSetWdrR(" + args[i + 1] + ")");
      std::printf("rc=%d\n", dev.cameraSetWdrR(int(num(1))));
      i += 1;
    } else if (op == "faceae-get") {
      bool v = false;
      mark("cameraGetFaceAER()");
      int rc = dev.cameraGetFaceAER(v);
      std::printf("rc=%d faceae=%d\n", rc, int(v));
    } else if (op == "faceae") {
      mark("cameraSetFaceAER(" + args[i + 1] + ")");
      std::printf("rc=%d\n", dev.cameraSetFaceAER(int(num(1))));
      i += 1;
    } else if (op == "mirror-get") {
      int v = -1;
      mark("cameraGetMirrorFlipR()");
      int rc = dev.cameraGetMirrorFlipR(v);
      std::printf("rc=%d mirror=%d\n", rc, v);
    } else if (op == "mirror") {
      mark("cameraSetMirrorFlipR(" + args[i + 1] + ")");
      std::printf("rc=%d\n", dev.cameraSetMirrorFlipR(int(num(1))));
      i += 1;
    } else if (op == "hflip") {
      mark("cameraSetImageFlipHorizonU(" + args[i + 1] + ")");
      std::printf("rc=%d\n", dev.cameraSetImageFlipHorizonU(int(num(1))));
      i += 1;
    } else {
      std::fprintf(stderr, "unknown op %s\n", op.c_str());
      return 2;
    }
    pump(0.4);
  }
  return 0;
}

static int xlate(int argc, char **argv) {
  Dl_info info{};
  dladdr(reinterpret_cast<void *>(&Devices::get), &info);
  auto base = reinterpret_cast<uintptr_t>(info.dli_fbase);
  using Fn1 = int (*)(int);
  using Fn2 = int (*)(int, int);
  auto dev_to_v3 = reinterpret_cast<Fn1>(base + 0x4b8dc);
  auto set_to_v3 = reinterpret_cast<Fn1>(base + 0x4c03c);
  auto id_to_v3 = reinterpret_cast<Fn2>(base + 0x4c094);
  for (int i = 2; i + 2 < argc; i += 3) {
    int dev = std::atoi(argv[i]), set = std::atoi(argv[i + 1]), id = std::atoi(argv[i + 2]);
    int vd = dev_to_v3(dev), vs = set_to_v3(set), vi = id_to_v3(set, id);
    std::printf("abstract dev=%d set=%d id=0x%x -> wire dst=0x%02x set=%d id=0x%x word=0x%04x\n", dev, set, id, vd,
                vs, vi, (vs & 0x3f) | (vi << 6));
  }
  return 0;
}

int main(int argc, char **argv) {
  if (argc > 1 && std::string(argv[1]) == "xlate") return xlate(argc, argv);
  g_mark = reinterpret_cast<MarkFn>(dlsym(RTLD_DEFAULT, "capture_mark"));
  mark("startup");
  Devices &devs = Devices::get();
  devs.setEnableMdnsScan(false);
  std::shared_ptr<Device> dev;
  devs.setDevChangedCallback(
      [](std::string sn, bool in, void *) {
        std::printf("dev changed sn=%s in=%d\n", sn.c_str(), in);
        std::fflush(stdout);
      },
      nullptr);
  for (int i = 0; i < 100 && !dev; i++) {
    pump(0.1);
    auto list = devs.getDevList();
    if (!list.empty()) dev = list.front();
  }
  if (!dev) {
    std::fprintf(stderr, "no OBSBOT device found\n");
    return 1;
  }
  pump(1.5);
  mark("connected");
  std::vector<std::string> args(argv + 1, argv + argc);
  int rc = run(*dev, args);
  mark("done");
  pump(0.5);
  std::_Exit(rc);
}
