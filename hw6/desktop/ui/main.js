// UI ходит только в команды Tauri (invoke), к backend напрямую не обращается.
const { invoke } = window.__TAURI__.core;

const KIND = { socket: "розетка", thermometer: "термометр" };
const STATUS = { on: "включено", off: "выключено" };

let selectedRoom = null;   // id выбранной комнаты
let selectedDevice = null; // id выбранного устройства
let loading = 0;

const $ = (id) => document.getElementById(id);

// --- загрузка и ошибки ---

function setLoading(on) {
  loading += on ? 1 : -1;
  $("loading").hidden = loading === 0;
}

function showError(msg) {
  $("error").querySelector("span").textContent = msg;
  $("error").hidden = false;
}

// обёртка над invoke: показывает "загрузка…" и ошибку, ошибку пробрасывает дальше
async function call(cmd, args = {}) {
  $("error").hidden = true;
  setLoading(true);
  try {
    return await invoke(cmd, args);
  } catch (e) {
    showError(String(e));
    throw e;
  } finally {
    setLoading(false);
  }
}

// --- комнаты ---

async function loadRooms() {
  const rooms = await call("list_rooms");
  const list = $("rooms");
  list.innerHTML = "";
  for (const room of rooms) {
    const li = document.createElement("li");
    li.textContent = room.name;
    const badge = document.createElement("span");
    badge.className = "badge";
    badge.textContent = room.devices;
    li.append(badge);
    if (room.id === selectedRoom) li.classList.add("selected");
    li.onclick = () => selectRoom(room.id).catch(() => {});
    list.append(li);
  }
  $("rooms-empty").hidden = rooms.length > 0;
}

async function selectRoom(id) {
  selectedRoom = id;
  selectedDevice = null;
  $("device-info").hidden = true;
  await showRoom();
  await loadRooms();
}

async function showRoom() {
  if (selectedRoom === null) {
    $("room-info").hidden = true;
    $("room-none").hidden = false;
    return;
  }
  let room;
  try {
    room = await call("get_room", { roomId: selectedRoom });
  } catch (e) {
    // комнату могли удалить
    selectedRoom = null;
    $("room-info").hidden = true;
    $("room-none").hidden = false;
    throw e;
  }
  $("room-title").textContent = room.name;
  $("room-id").textContent = room.id;
  $("room-count").textContent = room.devices;
  $("room-none").hidden = true;
  $("room-info").hidden = false;
  await loadDevices();
}

async function addRoom(event) {
  event.preventDefault();
  const name = $("room-name").value.trim();
  if (!name) return;
  const room = await call("add_room", { name });
  $("room-name").value = "";
  await selectRoom(room.id);
}

async function deleteRoom() {
  await call("delete_room", { roomId: selectedRoom });
  selectedRoom = null;
  selectedDevice = null;
  $("device-info").hidden = true;
  await showRoom();
  await loadRooms();
}

// --- устройства ---

async function loadDevices() {
  const devices = await call("list_devices", { roomId: selectedRoom });
  const list = $("devices");
  list.innerHTML = "";
  for (const d of devices) {
    const li = document.createElement("li");
    li.textContent = d.name;
    const info = document.createElement("span");
    info.className = "badge status-" + d.status;
    info.textContent = KIND[d.kind] + ", " + STATUS[d.status];
    li.append(info);
    if (d.id === selectedDevice) li.classList.add("selected");
    li.onclick = () => selectDevice(d.id).catch(() => {});
    list.append(li);
  }
  $("devices-empty").hidden = devices.length > 0;
}

async function selectDevice(id) {
  selectedDevice = id;
  const d = await call("get_device", { roomId: selectedRoom, deviceId: id });
  $("device-id").textContent = d.id;
  $("device-title").textContent = d.name;
  $("device-type").textContent = KIND[d.kind];
  $("device-state").textContent = STATUS[d.status];
  $("device-state").className = "status-" + d.status;
  $("device-info").hidden = false;
  await loadDevices();
}

async function addDevice(event) {
  event.preventDefault();
  const name = $("device-name").value.trim();
  if (!name) return;
  await call("add_device", {
    roomId: selectedRoom,
    name,
    kind: $("device-kind").value,
    status: $("device-status").value,
  });
  $("device-name").value = "";
  await showRoom();
  await loadRooms();
}

async function deleteDevice() {
  await call("delete_device", { roomId: selectedRoom, deviceId: selectedDevice });
  selectedDevice = null;
  $("device-info").hidden = true;
  await showRoom();
  await loadRooms();
}

// --- отчёт ---

async function loadReport() {
  const r = await call("get_report");
  $("r-rooms").textContent = r.rooms_count;
  $("r-devices").textContent = r.devices_count;
  $("r-sockets").textContent = r.sockets;
  $("r-thermometers").textContent = r.thermometers;
  $("r-on").textContent = r.on;
  $("r-off").textContent = r.off;

  const body = $("r-list");
  body.innerHTML = "";
  for (const room of r.rooms) {
    const tr = document.createElement("tr");
    const name = document.createElement("td");
    name.textContent = room.name;
    const count = document.createElement("td");
    count.textContent = room.devices;
    tr.append(name, count);
    body.append(tr);
  }
  $("report").hidden = false;
}

// --- старт ---

// ошибки уже показаны в call(), здесь их просто глушим
const safe = (fn) => (...args) => fn(...args).catch(() => {});

$("room-form").onsubmit = safe(addRoom);
$("device-form").onsubmit = safe(addDevice);
$("room-delete").onclick = safe(deleteRoom);
$("device-delete").onclick = safe(deleteDevice);
$("report-btn").onclick = safe(loadReport);
$("refresh-btn").onclick = safe(loadRooms);
$("error-close").onclick = () => ($("error").hidden = true);

invoke("backend_url").then((url) => ($("backend").textContent = "backend: " + url));
safe(loadRooms)();
