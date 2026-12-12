using System;
using System.Collections.Generic;
using System.Linq;
using System.IO;
using Network;
using Newtonsoft.Json;
using Newtonsoft.Json.Linq;
using Oxide.Core;
using UnityEngine;

namespace Oxide.Plugins
{
    [Info("RustForgePlayers", "RustForge", "1.1.0")]
    [Description("Player sessions, combat, and moderation events for RustForge")]
    public sealed class RustForgePlayers : RustPlugin
    {
        private const int EventLimit = 12000;
        private Journal journal;
        private readonly Dictionary<ulong, List<JObject>> hits = new Dictionary<ulong, List<JObject>>();
        private readonly Dictionary<ulong, long> queueSample = new Dictionary<ulong, long>();
        private readonly Dictionary<string, JObject> staffTargets = new Dictionary<string, JObject>();
        private bool dirty;

        private sealed class Journal
        {
            public long Sequence;
            public long DroppedThrough;
            public List<JObject> Events = new List<JObject>();
            public Dictionary<ulong, long> Mutes = new Dictionary<ulong, long>();
        }

        private static long Now() => DateTimeOffset.UtcNow.ToUnixTimeSeconds();

        private void Init()
        {
            journal = Interface.Oxide.DataFileSystem.ReadObject<Journal>(Name) ?? new Journal();
            PrunePrivateData();
            timer.Every(3600f, PrunePrivateData);
            timer.Every(15f, Save);
            timer.Every(5f, ExpireMutes);
        }

        private void OnServerInitialized()
        {
            foreach (var player in BasePlayer.activePlayerList) OnPlayerConnected(player);
        }

        private void Save()
        {
            if (!dirty) return;
            Interface.Oxide.DataFileSystem.WriteObject(Name, journal);
            dirty = false;
        }

        private void Unload() => Save();
        private void OnServerSave() => Save();

        private void Push(JObject row)
        {
            journal.Sequence = Math.Max(journal.Sequence + 1, DateTimeOffset.UtcNow.ToUnixTimeMilliseconds());
            row["seq"] = journal.Sequence;
            row["at"] = Now();
            journal.Events.Add(row);
            if (journal.Events.Count > EventLimit + 256)
            {
                var count = journal.Events.Count - EventLimit;
                journal.DroppedThrough = Math.Max(journal.DroppedThrough, (long)journal.Events[count - 1]["seq"]);
                journal.Events.RemoveRange(0, count);
            }
            dirty = true;
        }

        private void PrunePrivateData()
        {
            var at = Now();
            if (journal.Events.RemoveAll(row => (string)row["kind"] == "chat" && (long)row["at"] < at - 14 * 86400) > 0)
                dirty = true;
            foreach (var row in journal.Events)
                if (row["ip"] != null && (long)row["at"] < at - 30 * 86400)
                    dirty |= row.Remove("ip");
        }

        private void Phase(string kind, Connection connection)
        {
            if (connection == null || connection.userid == 0) return;
            Push(new JObject { ["kind"] = kind, ["steam"] = connection.userid.ToString(),
                ["name"] = connection.username ?? "", ["ip"] = connection.ipaddress ?? "" });
        }

        private void OnUserApprove(Connection connection) => Phase("loading", connection);

        private void OnQueueUpdate(Connection connection, int position)
        {
            if (connection == null || connection.userid == 0) return;
            var at = Now();
            if (queueSample.TryGetValue(connection.userid, out var previous) && at - previous < 20) return;
            queueSample[connection.userid] = at;
            Phase("queue", connection);
        }

        private void OnClientDisconnected(Connection connection, string reason)
        {
            if (connection != null) queueSample.Remove(connection.userid);
            Phase("offline", connection);
        }

        private void OnPlayerConnected(BasePlayer player)
        {
            if (player == null || player.IsNpc) return;
            queueSample.Remove(player.userID);
            var connection = player.net?.connection;
            Push(new JObject { ["kind"] = "online", ["steam"] = player.UserIDString, ["name"] = player.displayName,
                ["ip"] = connection?.ipaddress ?? "", ["system"] = connection == null ? "" : connection.info.GetString("global.os", "") });
            if (journal.Mutes.TryGetValue(player.userID, out var expiry) && (expiry == 0 || expiry > Now()))
                player.SetPlayerFlag(BasePlayer.PlayerFlags.ChatMute, true);
        }

        private void OnPlayerDisconnected(BasePlayer player, string reason)
        {
            if (player == null || player.IsNpc) return;
            hits.Remove(player.userID);
            Push(new JObject { ["kind"] = "offline", ["steam"] = player.UserIDString, ["name"] = player.displayName });
        }

        private static string Weapon(HitInfo hit) =>
            hit?.Weapon?.GetItem()?.info?.shortname ?? hit?.WeaponPrefab?.ShortPrefabName ?? "";

        private void OnEntityTakeDamage(BasePlayer player, HitInfo hit)
        {
            var attacker = hit?.InitiatorPlayer;
            if (player == null || player.IsNpc || attacker == null || attacker.IsNpc || attacker == player) return;
            if (!hits.TryGetValue(player.userID, out var series)) hits[player.userID] = series = new List<JObject>();
            var at = Now();
            series.RemoveAll(value => (long)value["at"] < at - 90);
            if (series.Count >= 128) series.RemoveAt(0);
            series.Add(new JObject { ["at"] = at, ["steam"] = attacker.UserIDString, ["name"] = attacker.displayName,
                ["weapon"] = Weapon(hit), ["damage"] = hit.damageTypes.Total(), ["headshot"] = hit.isHeadshot,
                ["distance"] = Vector3.Distance(attacker.transform.position, player.transform.position) });
        }

        private void OnPlayerDeath(BasePlayer player, HitInfo hit)
        {
            if (player == null || player.IsNpc) return;
            var attacker = hit?.InitiatorPlayer;
            var npc = attacker != null && attacker.IsNpc ? attacker.ShortPrefabName : "";
            if (attacker != null && attacker.IsNpc) attacker = null;
            var position = player.transform.position;
            hits.TryGetValue(player.userID, out var series);
            hits.Remove(player.userID);
            Push(new JObject { ["kind"] = "fight", ["steam"] = attacker?.UserIDString ?? "",
                ["name"] = attacker?.displayName ?? "", ["other"] = player.UserIDString, ["opponentName"] = player.displayName,
                ["cause"] = hit == null ? "" : hit.damageTypes.GetMajorityDamageType().ToString(), ["npc"] = npc,
                ["weapon"] = Weapon(hit), ["headshot"] = hit != null && hit.isHeadshot,
                ["distance"] = attacker != null ? (JToken)Vector3.Distance(attacker.transform.position, position) : JValue.CreateNull(),
                ["x"] = position.x, ["z"] = position.z, ["seed"] = ConVar.Server.seed, ["worldSize"] = ConVar.Server.worldsize,
                ["hits"] = new JArray((series ?? new List<JObject>()).Where(row => (long)row["at"] >= Now() - 90)) });
        }

        private void OnPlayerChat(BasePlayer player, string message, ConVar.Chat.ChatChannel channel)
        {
            if (player == null || player.IsNpc || channel != ConVar.Chat.ChatChannel.Global || string.IsNullOrEmpty(message)) return;
            Push(new JObject { ["kind"] = "chat", ["steam"] = player.UserIDString, ["name"] = player.displayName,
                ["text"] = message.Substring(0, Math.Min(message.Length, 1000)) });
        }

        private void OnDemoRecordingStarted(string filename, BasePlayer player) => Demo("Started", filename, player);

        private void OnDemoRecordingStop(string filename, BasePlayer player) => Demo("Stopped", filename, player);

        private void Demo(string action, string filename, BasePlayer player)
        {
            if (player == null || string.IsNullOrEmpty(filename)) return;
            Push(new JObject { ["kind"] = "demo", ["steam"] = player.UserIDString, ["name"] = player.displayName,
                ["action"] = action, ["text"] = Path.GetFileName(filename) });
        }

        private void OnNewSave(string filename) => Push(new JObject { ["kind"] = "wipe", ["text"] = Path.GetFileName(filename) });

        private void OnServerCommand(ConsoleSystem.Arg arg)
        {
            var staff = arg?.Player();
            if (staff == null || !staff.IsAdmin || arg.cmd == null) return;
            var name = arg.cmd.FullName;
            var target = arg.Args != null && arg.Args.Length > 0 ? arg.Args[0].ToString() : "";
            var action = name.Split('.').Last();
            var identified = target.Length == 17 && ulong.TryParse(target, out _);
            var moderation = identified && new[] { "banid", "ban", "unban", "kick", "mute", "unmute", "ownerid",
                "moderatorid", "removeowner", "removemoderator" }.Contains(action);
            var reason = moderation && (action == "kick" || action == "ban" || action == "banid")
                ? (arg.Args.Length > (action == "kick" ? 1 : 2) ? arg.Args[action == "kick" ? 1 : 2].ToString() : "") : "";
            Push(new JObject { ["kind"] = "staff", ["steam"] = identified ? target : "",
                ["actor"] = staff.UserIDString, ["actorName"] = staff.displayName, ["action"] = name, ["text"] = reason });
            if (moderation)
            {
                if (staffTargets.Count > 256) staffTargets.Clear();
                staffTargets[target] = new JObject { ["at"] = Now(), ["actor"] = staff.UserIDString, ["actorName"] = staff.displayName };
            }
        }

        private void RecordModeration(string action, string id, string name, string reason, long expiry = 0)
        {
            if (string.IsNullOrEmpty(id)) return;
            staffTargets.TryGetValue(id, out var source);
            if (source != null && Now() - (long)source["at"] > 2) source = null;
            Push(new JObject { ["kind"] = "moderation", ["steam"] = id, ["name"] = name ?? "",
                ["actor"] = (string)source?["actor"] ?? "Server", ["actorName"] = (string)source?["actorName"] ?? "",
                ["action"] = action, ["text"] = reason ?? "", ["expires"] = expiry });
        }

        private void OnUserBanned(string name, string id, string address, string reason, long expiry) =>
            RecordModeration("banid", id, name, reason, expiry);

        private void OnUserUnbanned(string name, string id, string address) =>
            RecordModeration("unban", id, name, "");

        private void OnUserKicked(Oxide.Core.Libraries.Covalence.IPlayer player, string reason)
        {
            if (player != null) RecordModeration("kick", player.Id, player.Name, reason);
        }

        [ConsoleCommand("rustforge.players")]
        private void Events(ConsoleSystem.Arg arg)
        {
            if (arg.Connection != null) return;
            long.TryParse(arg.GetString(0), out var after);
            var events = journal.Events.Where(row => (long)row["seq"] > after).Take(128);
            arg.ReplyWith(arg.GetString(1) == "meta" ? JsonConvert.SerializeObject(new { events, droppedThrough = journal.DroppedThrough })
                : JsonConvert.SerializeObject(events));
        }

        [ConsoleCommand("rustforge.player.teleport")]
        private void Teleport(ConsoleSystem.Arg arg)
        {
            if (arg.Connection != null) return;
            if (!ulong.TryParse(arg.GetString(0), out var from) || !ulong.TryParse(arg.GetString(1), out var to))
            { arg.ReplyWith("ERROR: invalid Steam ID"); return; }
            var source = BasePlayer.FindByID(from);
            var target = BasePlayer.FindByID(to);
            if (source == null || target == null || !source.IsConnected || !target.IsConnected || source.IsDead() || target.IsDead())
            { arg.ReplyWith("ERROR: both players must be online and alive"); return; }
            source.Teleport(target.transform.position);
            arg.ReplyWith("OK");
        }

        [ConsoleCommand("rustforge.player.mute")]
        private void Mute(ConsoleSystem.Arg arg)
        {
            if (arg.Connection != null) return;
            if (!ulong.TryParse(arg.GetString(0), out var id) || !long.TryParse(arg.GetString(1), out var expiry))
            { arg.ReplyWith("ERROR: invalid mute"); return; }
            if (expiry < 0) journal.Mutes.Remove(id);
            else journal.Mutes[id] = expiry;
            BasePlayer.FindByID(id)?.SetPlayerFlag(BasePlayer.PlayerFlags.ChatMute, expiry >= 0);
            dirty = true;
            Save();
            arg.ReplyWith("OK");
        }

        private void ExpireMutes()
        {
            var at = Now();
            foreach (var id in journal.Mutes.Where(entry => entry.Value != 0 && entry.Value <= at).Select(entry => entry.Key).ToArray())
            {
                journal.Mutes.Remove(id);
                BasePlayer.FindByID(id)?.SetPlayerFlag(BasePlayer.PlayerFlags.ChatMute, false);
                dirty = true;
            }
        }
    }
}
