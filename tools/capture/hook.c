#include <IOKit/IOCFPlugIn.h>
#include <IOKit/IOKitLib.h>
#include <IOKit/usb/IOUSBLib.h>
#include <mach/mach.h>
#include <pthread.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define DYLD_INTERPOSE(_replacement, _replacee)                                   \
  __attribute__((used)) static struct {                                           \
    const void *replacement;                                                      \
    const void *replacee;                                                         \
  } _interpose_##_replacee __attribute__((section("__DATA,__interpose"))) = {     \
      (const void *)(unsigned long)&_replacement,                                 \
      (const void *)(unsigned long)&_replacee}

typedef IOReturn (*ControlRequestFn)(void *self, UInt8 pipe, IOUSBDevRequest *req);
typedef IOReturn (*DeviceRequestFn)(void *self, IOUSBDevRequest *req);
typedef HRESULT (*QueryInterfaceFn)(void *self, REFIID iid, LPVOID *ppv);

enum { kVtableSlots = sizeof(IOUSBInterfaceInterface942) / sizeof(void *) };
enum { kIfaceControlRequest = 24, kDeviceDeviceRequest = 26 };

static pthread_mutex_t g_mu = PTHREAD_MUTEX_INITIALIZER;
static FILE *g_log;
static ControlRequestFn g_iface_control_request;
static DeviceRequestFn g_device_request;
static QueryInterfaceFn g_plugin_qi;

static FILE *log_file(void) {
  if (!g_log) {
    const char *path = getenv("CAPTURE_LOG");
    g_log = fopen(path ? path : "/dev/stderr", "a");
    setvbuf(g_log, NULL, _IOLBF, 0);
  }
  return g_log;
}

__attribute__((visibility("default"))) void capture_mark(const char *label) {
  pthread_mutex_lock(&g_mu);
  fprintf(log_file(), "### %s\n", label);
  pthread_mutex_unlock(&g_mu);
}

static void dump(const char *kind, const IOUSBDevRequest *req, IOReturn rc) {
  const UInt8 *data = (const UInt8 *)req->pData;
  UInt32 n = (req->bmRequestType & 0x80) ? req->wLenDone : req->wLength;
  pthread_mutex_lock(&g_mu);
  FILE *f = log_file();
  fprintf(f, "%s bm=%02x req=%02x wValue=%04x wIndex=%04x wLength=%u rc=%08x done=%u data=", kind,
          req->bmRequestType, req->bRequest, req->wValue, req->wIndex, req->wLength, rc,
          (unsigned)req->wLenDone);
  for (UInt32 i = 0; data && i < n; i++) fprintf(f, "%02x", data[i]);
  fputc('\n', f);
  pthread_mutex_unlock(&g_mu);
}

static IOReturn wrapped_control_request(void *self, UInt8 pipe, IOUSBDevRequest *req) {
  IOReturn rc = g_iface_control_request(self, pipe, req);
  dump("CTRL", req, rc);
  return rc;
}

static IOReturn wrapped_device_request(void *self, IOUSBDevRequest *req) {
  IOReturn rc = g_device_request(self, req);
  dump("DEVR", req, rc);
  return rc;
}

static void **clone_vtable(void **vtable) {
  void **copy = calloc(kVtableSlots, sizeof(void *));
  vm_size_t got = 0;
  vm_read_overwrite(mach_task_self(), (vm_address_t)vtable, kVtableSlots * sizeof(void *),
                    (vm_address_t)copy, &got);
  return copy;
}

static int iid_is(REFIID iid, CFUUIDRef uuid) {
  CFUUIDBytes b = CFUUIDGetUUIDBytes(uuid);
  return memcmp(&iid, &b, sizeof b) == 0;
}

static HRESULT wrapped_plugin_qi(void *self, REFIID iid, LPVOID *ppv) {
  HRESULT hr = g_plugin_qi(self, iid, ppv);
  if (hr != S_OK || !ppv || !*ppv) return hr;
  void ***obj = (void ***)*ppv;
  int is_iface = iid_is(iid, kIOUSBInterfaceInterfaceID) || iid_is(iid, kIOUSBInterfaceInterfaceID190) ||
                 iid_is(iid, kIOUSBInterfaceInterfaceID197) || iid_is(iid, kIOUSBInterfaceInterfaceID220) ||
                 iid_is(iid, kIOUSBInterfaceInterfaceID300) || iid_is(iid, kIOUSBInterfaceInterfaceID500) ||
                 iid_is(iid, kIOUSBInterfaceInterfaceID650) || iid_is(iid, kIOUSBInterfaceInterfaceID700) ||
                 iid_is(iid, kIOUSBInterfaceInterfaceID800) || iid_is(iid, kIOUSBInterfaceInterfaceID942) ||
                 iid_is(iid, kIOUSBInterfaceInterfaceID182) || iid_is(iid, kIOUSBInterfaceInterfaceID183) ||
                 iid_is(iid, kIOUSBInterfaceInterfaceID192) || iid_is(iid, kIOUSBInterfaceInterfaceID245);
  int is_device = iid_is(iid, kIOUSBDeviceInterfaceID) || iid_is(iid, kIOUSBDeviceInterfaceID182) ||
                  iid_is(iid, kIOUSBDeviceInterfaceID187) || iid_is(iid, kIOUSBDeviceInterfaceID197) ||
                  iid_is(iid, kIOUSBDeviceInterfaceID245) || iid_is(iid, kIOUSBDeviceInterfaceID300) ||
                  iid_is(iid, kIOUSBDeviceInterfaceID320) || iid_is(iid, kIOUSBDeviceInterfaceID500) ||
                  iid_is(iid, kIOUSBDeviceInterfaceID650) || iid_is(iid, kIOUSBDeviceInterfaceID942);
  if (!is_iface && !is_device) return hr;
  void **copy = clone_vtable(*obj);
  pthread_mutex_lock(&g_mu);
  if (is_iface) {
    if (!g_iface_control_request) g_iface_control_request = (ControlRequestFn)copy[kIfaceControlRequest];
    copy[kIfaceControlRequest] = (void *)wrapped_control_request;
  } else {
    if (!g_device_request) g_device_request = (DeviceRequestFn)copy[kDeviceDeviceRequest];
    copy[kDeviceDeviceRequest] = (void *)wrapped_device_request;
  }
  fprintf(log_file(), "### hooked %s interface %p\n", is_iface ? "usb-iface" : "usb-device", (void *)obj);
  pthread_mutex_unlock(&g_mu);
  *obj = copy;
  return hr;
}

static kern_return_t hooked_create_plugin(io_service_t service, CFUUIDRef plugin_type, CFUUIDRef interface_type,
                                          IOCFPlugInInterface ***plugin, SInt32 *score) {
  kern_return_t kr = IOCreatePlugInInterfaceForService(service, plugin_type, interface_type, plugin, score);
  if (kr != KERN_SUCCESS || !plugin || !*plugin) return kr;
  void ***obj = (void ***)*plugin;
  void **copy = clone_vtable(*obj);
  pthread_mutex_lock(&g_mu);
  if (!g_plugin_qi) g_plugin_qi = (QueryInterfaceFn)copy[1];
  pthread_mutex_unlock(&g_mu);
  copy[1] = (void *)wrapped_plugin_qi;
  *obj = copy;
  return kr;
}

DYLD_INTERPOSE(hooked_create_plugin, IOCreatePlugInInterfaceForService);
