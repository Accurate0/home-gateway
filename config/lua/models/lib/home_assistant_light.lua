local function rgb(hex)
	local value = tonumber((hex:gsub("^#", "")), 16)

	if value == nil then
		return nil
	end

	return { (value >> 16) & 0xff, (value >> 8) & 0xff, value & 0xff }
end

local function kelvin(mireds)
	return math.floor(1000000 / mireds + 0.5)
end

---@type LightEncoder
return function(input)
	local command = input.command

	if command.type == "toggle" then
		return { service = "light.toggle" }
	end

	if command.type ~= "set" then
		return nil
	end

	if command.on == false then
		return { service = "light.turn_off" }
	end

	local data = {
		brightness = command.brightness,
	}

	if command.colour_temp ~= nil then
		data.color_temp_kelvin = kelvin(command.colour_temp)
	end

	if command.colour ~= nil then
		local colour = rgb(command.colour)

		if colour == nil then
			return nil
		end

		data.rgb_color = colour
	end

	if next(data) == nil then
		return command.on and { service = "light.turn_on" } or nil
	end

	return { service = "light.turn_on", data = data }
end
