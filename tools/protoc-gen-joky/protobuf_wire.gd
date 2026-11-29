# Wire operations shared by generated GDScript messages.
extends RefCounted

var data: PackedByteArray
var offset := 0
var valid := true


func _init(input: PackedByteArray) -> void:
	data = input


static func put_varint(out: PackedByteArray, value: int) -> void:
	# Godot int stores the full uint64 bit pattern in a signed int64.
	while value < 0 or value >= 128:
		out.append((value & 127) | 128)
		value = (value >> 7) & 0x01ffffffffffffff
	out.append(value)


func varint() -> int:
	var value := 0
	for shift in range(0, 64, 7):
		if offset == data.size():
			break
		var byte := data[offset]
		offset += 1
		if shift == 63 and byte > 1:
			break
		value |= (byte & 127) << shift
		if byte < 128:
			return value
	valid = false
	return 0


func key() -> int:
	var tag := varint()
	if tag < 8 or tag > 0xffffffff or (tag & 7) > 5:
		valid = false
	return tag


func take(size: int) -> bool:
	if size < 0 or size > data.size() - offset:
		valid = false
		return false
	offset += size
	return true


func fixed(width: int) -> int:
	var start := offset
	if not take(width):
		return 0
	return data.decode_u32(start) if width == 4 else data.decode_s64(start)


static func put_fixed(out: PackedByteArray, value: int, width: int) -> void:
	var start := out.size()
	out.resize(start + width)
	if width == 4:
		out.encode_u32(start, value)
	else:
		out.encode_s64(start, value)


static func float_bits(value: float, width: int) -> int:
	var raw := PackedByteArray()
	raw.resize(width)
	if width == 4:
		raw.encode_float(0, value)
		return raw.decode_u32(0)
	raw.encode_double(0, value)
	return raw.decode_s64(0)


func real(width: int) -> float:
	var start := offset
	if not take(width):
		return 0.0
	return data.decode_float(start) if width == 4 else data.decode_double(start)


static func put_bytes(out: PackedByteArray, value: PackedByteArray) -> void:
	put_varint(out, value.size())
	out.append_array(value)


func bytes() -> PackedByteArray:
	var size := varint()
	var start := offset
	if not valid or not take(size):
		return PackedByteArray()
	return data.slice(start, offset)


func skip(tag: int, depth := 0) -> void:
	match tag & 7:
		0:
			varint()
		1:
			take(8)
		2:
			var size := varint()
			if valid:
				take(size)
		3:
			if depth < 64:
				while valid and offset < data.size():
					var nested := key()
					if (nested & 7) == 4:
						valid = valid and (nested >> 3) == (tag >> 3)
						return
					skip(nested, depth + 1)
			valid = false
		5:
			take(4)
		_:
			valid = false


func zigzag(bits: int) -> int:
	var raw := varint()
	if bits == 32:
		raw &= 0xffffffff
	return ((raw >> 1) & 0x7fffffffffffffff) ^ -(raw & 1)


func text() -> String:
	var raw := bytes()
	var result := raw.get_string_from_utf8()
	# Godot strips one leading BOM. In a Protobuf string it is content.
	if raw.size() >= 3 and raw[0] == 0xef and raw[1] == 0xbb and raw[2] == 0xbf:
		result = String.chr(0xfeff) + result
	if result.to_utf8_buffer() != raw:
		valid = false
	return result
