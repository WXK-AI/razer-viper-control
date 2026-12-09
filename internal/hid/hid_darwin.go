//go:build darwin && cgo

package hid

/*
#cgo LDFLAGS: -framework IOKit -framework CoreFoundation -framework CoreGraphics -framework Cocoa
#include <IOKit/hid/IOHIDManager.h>
#include <CoreFoundation/CoreFoundation.h>
#include <CoreGraphics/CoreGraphics.h>
#include <stdint.h>
#include <stdbool.h>
#include <stdlib.h>

typedef struct {
    IOHIDManagerRef manager;
    IOHIDDeviceRef device;
} RazerIOKitHandle;

static RazerIOKitHandle razer_open_viper(int vid, int pid, int minFeatureLen) {
    RazerIOKitHandle out = {NULL, NULL};
    IOHIDManagerRef mgr = IOHIDManagerCreate(kCFAllocatorDefault, kIOHIDOptionsTypeNone);
    if (!mgr) return out;

    CFMutableDictionaryRef dict = CFDictionaryCreateMutable(
        kCFAllocatorDefault, 2, &kCFTypeDictionaryKeyCallBacks, &kCFTypeDictionaryValueCallBacks);
    CFNumberRef vidNum = CFNumberCreate(kCFAllocatorDefault, kCFNumberIntType, &vid);
    CFNumberRef pidNum = CFNumberCreate(kCFAllocatorDefault, kCFNumberIntType, &pid);
    CFDictionarySetValue(dict, CFSTR(kIOHIDVendorIDKey), vidNum);
    CFDictionarySetValue(dict, CFSTR(kIOHIDProductIDKey), pidNum);
    IOHIDManagerSetDeviceMatching(mgr, dict);
    CFRelease(vidNum);
    CFRelease(pidNum);
    CFRelease(dict);

    if (IOHIDManagerOpen(mgr, kIOHIDOptionsTypeNone) != kIOReturnSuccess) {
        CFRelease(mgr);
        return out;
    }
    CFSetRef set = IOHIDManagerCopyDevices(mgr);
    if (!set) {
        IOHIDManagerClose(mgr, kIOHIDOptionsTypeNone);
        CFRelease(mgr);
        return out;
    }
    CFIndex count = CFSetGetCount(set);
    if (count > 0) {
        IOHIDDeviceRef *devs = calloc((size_t)count, sizeof(IOHIDDeviceRef));
        CFSetGetValues(set, (const void **)devs);
        for (CFIndex i = 0; i < count; i++) {
            CFTypeRef prop = IOHIDDeviceGetProperty(devs[i], CFSTR(kIOHIDMaxFeatureReportSizeKey));
            int size = 0;
            if (prop && CFNumberGetValue((CFNumberRef)prop, kCFNumberIntType, &size) && size >= minFeatureLen) {
                if (IOHIDDeviceOpen(devs[i], kIOHIDOptionsTypeNone) == kIOReturnSuccess) {
                    CFRetain(devs[i]);
                    out.manager = mgr;
                    out.device = devs[i];
                    break;
                }
            }
        }
        free(devs);
    }
    CFRelease(set);
    if (!out.device) {
        IOHIDManagerClose(mgr, kIOHIDOptionsTypeNone);
        CFRelease(mgr);
    }
    return out;
}

static int32_t razer_set_report(IOHIDDeviceRef dev, const uint8_t *buf, CFIndex len) {
    return (int32_t)IOHIDDeviceSetReport(dev, kIOHIDReportTypeFeature, 0, buf, len);
}

static int32_t razer_get_report(IOHIDDeviceRef dev, uint8_t *buf, CFIndex *len) {
    return (int32_t)IOHIDDeviceGetReport(dev, kIOHIDReportTypeFeature, 0, buf, len);
}

static void razer_close_viper(RazerIOKitHandle h) {
    if (h.device) {
        IOHIDDeviceClose(h.device, kIOHIDOptionsTypeNone);
        CFRelease(h.device);
    }
    if (h.manager) {
        IOHIDManagerClose(h.manager, kIOHIDOptionsTypeNone);
        CFRelease(h.manager);
    }
}
*/
import "C"

import (
	"fmt"
	"sync"
	"time"
	"unsafe"

	"github.com/WXK-AI/razer-viper-control/internal/hardware"
	"github.com/WXK-AI/razer-viper-control/internal/models"
	"github.com/WXK-AI/razer-viper-control/internal/protocol"
)

type Permissions struct {
	InputMonitoring   bool `json:"inputMonitoring"`
	AccessibilityPost bool `json:"accessibilityPost"`
}

func QueryPermissions() Permissions {
	return Permissions{
		InputMonitoring:   bool(C.CGPreflightListenEventAccess()),
		AccessibilityPost: bool(C.CGPreflightPostEventAccess()),
	}
}

type IOKitTransport struct {
	mu     sync.Mutex
	handle C.RazerIOKitHandle
}

func (t *IOKitTransport) Name() string        { return "IOKit HID (macOS CGO)" }
func (t *IOKitTransport) Open() error         { return nil }
func (t *IOKitTransport) Sleep(d time.Duration) { time.Sleep(d) }
func (t *IOKitTransport) Close() {
	t.mu.Lock()
	defer t.mu.Unlock()
	if t.handle.device != 0 {
		C.razer_close_viper(t.handle)
		t.handle.device = 0
		t.handle.manager = 0
	}
}

func (t *IOKitTransport) SetFeatureReport(report [protocol.ReportLength]byte) error {
	t.mu.Lock()
	defer t.mu.Unlock()
	if t.handle.device == 0 {
		return hardware.ErrDeviceNotOpen
	}
	rc := C.razer_set_report(t.handle.device, (*C.uint8_t)(unsafe.Pointer(&report[0])), C.CFIndex(protocol.ReportLength))
	if rc != 0 {
		return fmt.Errorf("IOHIDDeviceSetReport failed: %d", rc)
	}
	return nil
}

func (t *IOKitTransport) GetFeatureReport() ([protocol.ReportLength]byte, error) {
	t.mu.Lock()
	defer t.mu.Unlock()
	var out [protocol.ReportLength]byte
	if t.handle.device == 0 {
		return out, hardware.ErrDeviceNotOpen
	}
	n := C.CFIndex(protocol.ReportLength)
	rc := C.razer_get_report(t.handle.device, (*C.uint8_t)(unsafe.Pointer(&out[0])), &n)
	if rc != 0 {
		return out, fmt.Errorf("IOHIDDeviceGetReport failed: %d", rc)
	}
	return out, nil
}

func OpenBestAvailable(forceSim bool) hardware.Transport {
	if !forceSim {
		h := C.razer_open_viper(C.int(models.VendorID), C.int(models.ProductID), C.int(models.FeatureReportLength))
		if h.device != 0 {
			return &IOKitTransport{handle: h}
		}
	}
	return hardware.NewMockViperDevice()
}
