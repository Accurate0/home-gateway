local model = test.load("models/home_assistant/nanoleaf_a60")

local function decode(state, attributes)
	return model.decode({ entity_id = "light.living_room_entry_light", state = state, attributes = attributes or {} })
end

local function encode(command, on)
	return model.encode.light({ command = command, current = { on = on or false } })
end

---@type LuaTestSuite
return {
	["decodes a colour temperature reading into mireds"] = function()
		test.eq(
			decode("on", { color_mode = "color_temp", brightness = 200, color_temp_kelvin = 2700, rgb_color = { 255, 167, 87 } }),
			{ light = { state = "ON", brightness = 200, color_temp = 370 } }
		)
	end,

	["decodes a colour reading into hex"] = function()
		test.eq(
			decode("on", { color_mode = "hs", brightness = 80, rgb_color = { 255, 0, 16 } }),
			{ light = { state = "ON", brightness = 80, color = { hex = "#ff0010" } } }
		)
	end,

	["decodes off and ignores unavailable"] = function()
		test.eq(decode("off", { brightness = nil }), { light = { state = "OFF" } })
		test.eq(decode("unavailable"), {})
	end,

	["turns off without data"] = function()
		test.eq(encode({ type = "set", on = false, brightness = 100 }), { service = "light.turn_off" })
	end,

	["turns on with brightness, kelvin and rgb"] = function()
		test.eq(
			encode({ type = "set", on = true, brightness = 128, colour_temp = 250 }),
			{ service = "light.turn_on", data = { brightness = 128, color_temp_kelvin = 4000 } }
		)
		test.eq(
			encode({ type = "set", colour = "#00ff80" }),
			{ service = "light.turn_on", data = { rgb_color = { 0, 255, 128 } } }
		)
		test.eq(encode({ type = "set", on = true }), { service = "light.turn_on" })
	end,

	["toggles through home assistant"] = function()
		test.eq(encode({ type = "toggle" }, true), { service = "light.toggle" })
	end,

	["cannot move brightness or colour temperature"] = function()
		test.eq(encode({ type = "set" }), nil)
		test.eq(encode({ type = "brightness_move", value = 40, on_off = false }), nil)
		test.eq(encode({ type = "colour_temp_move", value = 0 }), nil)
	end,
}
