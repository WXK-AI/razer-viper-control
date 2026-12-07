package protocol

import (
	"encoding/binary"
	"errors"
	"fmt"

	"github.com/WXK-AI/razer-viper-control/internal/models"
)

const (
	ReportLength   = models.FeatureReportLength
	ArgumentLength = 80
)

const (
	StatusNewCommand   uint8 = 0x00
	StatusBusy         uint8 = 0x01
	StatusSuccessful   uint8 = 0x02
	StatusFailure      uint8 = 0x03
	StatusTimeout      uint8 = 0x04
	StatusNotSupported uint8 = 0x05
)

const (
	VarStorageNoStore uint8 = 0x00
	VarStorageStore   uint8 = 0x01
)

var (
	ErrInvalidLength       = errors.New("protocol: expected 90-byte feature report")
	ErrInvalidDataSize     = errors.New("protocol: data size exceeds 80 bytes")
	ErrInvalidDPI          = errors.New("protocol: DPI out of range 100..30000")
	ErrUnsupportedPolling  = errors.New("protocol: unsupported polling rate (must be 125, 500, or 1000 Hz)")
	ErrInvalidStageCount   = errors.New("protocol: stage count must be 1..5")
	ErrInvalidActiveStage  = errors.New("protocol: active stage out of bounds")
	ErrStageCountMismatch  = errors.New("protocol: X and Y stage counts mismatch")
	ErrTruncatedDPIPayload = errors.New("protocol: truncated DPI stages payload")
)

type RazerReport struct {
	Status           uint8
	TransactionID    uint8
	RemainingPackets uint16
	ProtocolType     uint8
	DataSize         uint8
	CommandClass     uint8
	CommandID        uint8
	Arguments        [ArgumentLength]uint8
	CRC              uint8
	Reserved         uint8
}

func CalculateCRC(raw [ReportLength]byte) uint8 {
	var x uint8
	for i := 2; i < 88; i++ {
		x ^= raw[i]
	}
	return x
}

func (r *RazerReport) ToBytes() [ReportLength]byte {
	var out [ReportLength]byte
	out[0] = r.Status
	out[1] = r.TransactionID
	binary.BigEndian.PutUint16(out[2:4], r.RemainingPackets)
	out[4] = r.ProtocolType
	out[5] = r.DataSize
	out[6] = r.CommandClass
	out[7] = r.CommandID
	copy(out[8:88], r.Arguments[:])
	out[88] = r.CRC
	out[89] = r.Reserved
	return out
}

func FromBytes(raw []byte) (RazerReport, error) {
	if len(raw) != ReportLength {
		return RazerReport{}, fmt.Errorf("%w: got %d", ErrInvalidLength, len(raw))
	}
	if raw[5] > ArgumentLength {
		return RazerReport{}, fmt.Errorf("%w: got %d", ErrInvalidDataSize, raw[5])
	}
	var rep RazerReport
	rep.Status = raw[0]
	rep.TransactionID = raw[1]
	rep.RemainingPackets = binary.BigEndian.Uint16(raw[2:4])
	rep.ProtocolType = raw[4]
	rep.DataSize = raw[5]
	rep.CommandClass = raw[6]
	rep.CommandID = raw[7]
	copy(rep.Arguments[:], raw[8:88])
	rep.CRC = raw[88]
	rep.Reserved = raw[89]
	return rep, nil
}

func (r *RazerReport) RefreshCRC() {
	r.CRC = CalculateCRC(r.ToBytes())
}

func (r *RazerReport) HasValidCRC() bool {
	return CalculateCRC(r.ToBytes()) == r.CRC
}

func (r *RazerReport) FormatHex() string {
	b := r.ToBytes()
	const hexDigits = "0123456789ABCDEF"
	buf := make([]byte, ReportLength*3-1)
	pos := 0
	for i := 0; i < ReportLength; i++ {
		if i > 0 {
			buf[pos] = ' '
			pos++
		}
		buf[pos] = hexDigits[b[i]>>4]
		buf[pos+1] = hexDigits[b[i]&0x0F]
		pos += 2
	}
	return string(buf)
}

func MakeCommand(cmdClass, cmdID, dataSize uint8, args ...uint8) RazerReport {
	var rep RazerReport
	rep.TransactionID = models.TransactionID
	rep.DataSize = dataSize
	rep.CommandClass = cmdClass
	rep.CommandID = cmdID
	if len(args) > 0 {
		copy(rep.Arguments[:], args)
	}
	rep.RefreshCRC()
	return rep
}

func GetBatteryLevel() RazerReport    { return MakeCommand(0x07, 0x80, 0x02) }
func GetChargingStatus() RazerReport  { return MakeCommand(0x07, 0x84, 0x02) }
func GetPollingRate() RazerReport     { return MakeCommand(0x00, 0x85, 0x01) }
func GetDPI() RazerReport             { return MakeCommand(0x04, 0x85, 0x07, VarStorageNoStore) }
func GetDPIStages() RazerReport       { return MakeCommand(0x04, 0x86, 0x26, VarStorageStore) }
func GetScrollMode() RazerReport      { return MakeCommand(0x02, 0x94, 0x02, VarStorageStore) }
func GetScrollAcceleration() RazerReport { return MakeCommand(0x02, 0x96, 0x02, VarStorageStore) }
func GetScrollSmartReel() RazerReport { return MakeCommand(0x02, 0x97, 0x02, VarStorageStore) }

func SetPollingRate(hz uint16) (RazerReport, error) {
	var code uint8
	switch hz {
	case 1000:
		code = 0x01
	case 500:
		code = 0x02
	case 125:
		code = 0x08
	default:
		return RazerReport{}, fmt.Errorf("%w: %d", ErrUnsupportedPolling, hz)
	}
	return MakeCommand(0x00, 0x05, 0x01, code), nil
}

func ValidateDPI(dpi uint16) error {
	if dpi < models.MinDPI || dpi > models.MaxDPI {
		return fmt.Errorf("%w: %d", ErrInvalidDPI, dpi)
	}
	return nil
}

func SetDPI(x, y uint16) (RazerReport, error) {
	if err := ValidateDPI(x); err != nil {
		return RazerReport{}, err
	}
	if err := ValidateDPI(y); err != nil {
		return RazerReport{}, err
	}
	return MakeCommand(
		0x04,
		0x05,
		0x07,
		VarStorageStore,
		uint8(x>>8), uint8(x),
		uint8(y>>8), uint8(y),
		0x00, 0x00,
	), nil
}

type DPIStageXY struct {
	X uint16 `json:"x"`
	Y uint16 `json:"y"`
}

func SetDPIStagesXY(activeStage int, stages []DPIStageXY) (RazerReport, error) {
	if len(stages) < 1 || len(stages) > models.MaxDPIStages {
		return RazerReport{}, ErrInvalidStageCount
	}
	if activeStage < 1 || activeStage > len(stages) {
		return RazerReport{}, ErrInvalidActiveStage
	}
	var args [ArgumentLength]uint8
	args[0] = VarStorageStore
	args[1] = uint8(activeStage)
	args[2] = uint8(len(stages))
	off := 3
	for idx, s := range stages {
		if err := ValidateDPI(s.X); err != nil {
			return RazerReport{}, err
		}
		if err := ValidateDPI(s.Y); err != nil {
			return RazerReport{}, err
		}
		args[off] = uint8(idx)
		args[off+1] = uint8(s.X >> 8)
		args[off+2] = uint8(s.X)
		args[off+3] = uint8(s.Y >> 8)
		args[off+4] = uint8(s.Y)
		args[off+5] = 0x00
		args[off+6] = 0x00
		off += 7
	}
	return MakeCommand(0x04, 0x06, 0x26, args[:]...), nil
}

func SetScrollMode(mode uint8) RazerReport {
	return MakeCommand(0x02, 0x14, 0x02, VarStorageStore, mode)
}

func SetScrollAcceleration(enabled bool) RazerReport {
	var b uint8
	if enabled {
		b = 0x01
	}
	return MakeCommand(0x02, 0x16, 0x02, VarStorageStore, b)
}

func SetScrollSmartReel(enabled bool) RazerReport {
	var b uint8
	if enabled {
		b = 0x01
	}
	return MakeCommand(0x02, 0x17, 0x02, VarStorageStore, b)
}

func (r *RazerReport) DecodeBatteryPercent() uint8 {
	raw := int(r.Arguments[1])
	pct := (raw*100 + 127) / 255
	if pct > 100 {
		return 100
	}
	return uint8(pct)
}

func (r *RazerReport) DecodeCharging() bool {
	return r.Arguments[1] != 0
}

func (r *RazerReport) DecodePollingRateHz() (uint16, bool) {
	switch r.Arguments[0] {
	case 0x01:
		return 1000, true
	case 0x02:
		return 500, true
	case 0x08:
		return 125, true
	default:
		return 0, false
	}
}

func (r *RazerReport) DecodeDPI() (uint16, uint16) {
	x := binary.BigEndian.Uint16(r.Arguments[1:3])
	y := binary.BigEndian.Uint16(r.Arguments[3:5])
	return x, y
}

func (r *RazerReport) DecodeDPIStagesInto(dst []DPIStageXY) (int, int, error) {
	count := int(r.Arguments[2])
	if count < 1 || count > models.MaxDPIStages {
		return 0, 0, ErrInvalidStageCount
	}
	required := 3 + count*7
	if int(r.DataSize) < required {
		return 0, 0, fmt.Errorf("%w: need %d, have %d", ErrTruncatedDPIPayload, required, r.DataSize)
	}
	active := int(r.Arguments[1])
	if active < 1 {
		active = 1
	}
	if active > count {
		active = count
	}
	off := 3
	for i := 0; i < count && i < len(dst); i++ {
		dst[i] = DPIStageXY{
			X: binary.BigEndian.Uint16(r.Arguments[off+1 : off+3]),
			Y: binary.BigEndian.Uint16(r.Arguments[off+3 : off+5]),
		}
		off += 7
	}
	return active, count, nil
}
