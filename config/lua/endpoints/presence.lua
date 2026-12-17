local presence = {}

local GEOFENCE = {
	admin_geolocation = true,
	admin_home = true,
}

local MODES = {
	exit = "away",
	entry = "home",
}

local function is_geofence(body)
	local alarm = type(body) == "table" and body.alarm or nil
	local triggers = type(alarm) == "table" and alarm.triggers or nil

	if type(triggers) ~= "table" then
		return false
	end

	for _, trigger in ipairs(triggers) do
		if type(trigger) == "table" and GEOFENCE[trigger.key] then
			return true
		end
	end

	return false
end

function presence.protect()
	local direction = request.query.direction
	local mode = MODES[direction]

	if mode == nil then
		return { status = 400, body = "direction must be `exit` or `entry`" }
	end

	if not is_geofence(request.json) then
		gw.log("ignoring a protect alarm without a geofence trigger: " .. (request.body or "<empty>"))
		return { status = 422, body = "no geofence trigger in the alarm" }
	end

	workflow.set_mode(mode)

	return { status = 200, body = { mode = mode } }
end

return presence
