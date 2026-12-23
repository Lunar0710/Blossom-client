package dev.horizonlab.parity;

import com.mojang.brigadier.CommandDispatcher;
import com.mojang.brigadier.tree.ArgumentCommandNode;
import com.mojang.brigadier.tree.CommandNode;
import java.io.PrintWriter;
import java.nio.file.Files;
import java.nio.file.Path;
import net.minecraft.commands.CommandBuildContext;
import net.minecraft.commands.CommandSourceStack;
import net.minecraft.commands.Commands;
import net.minecraft.commands.synchronization.SuggestionProviders;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.resources.Identifier;
import net.minecraft.world.flag.FeatureFlags;

/**
 * Lists the argument nodes of vanilla's full command tree (the ALL selection
 * the commands report shows) that carry a custom suggestion provider, with
 * the provider's network name as ClientboundCommandsPacket sends it
 * (minecraft:ask_server for server-only providers). One line per node: the
 * path of node names from the root, space separated, a tab, the provider id.
 */
public final class VanillaCommandSuggestionsExporter {
    public static void main(String[] args) throws Exception {
        ParityData.init();
        CommandDispatcher<CommandSourceStack> dispatcher = new Commands(Commands.CommandSelection.ALL,
            CommandBuildContext.simple(ParityData.lookup, FeatureFlags.VANILLA_SET)).getDispatcher();
        try (PrintWriter out = new PrintWriter(Files.newBufferedWriter(Path.of(args[0])))) {
            walk(dispatcher.getRoot(), "", out);
        }
    }

    static void walk(CommandNode<CommandSourceStack> node, String path, PrintWriter out) {
        for (CommandNode<CommandSourceStack> child : node.getChildren()) {
            String childPath = path.isEmpty() ? child.getName() : path + " " + child.getName();
            if (child instanceof ArgumentCommandNode<CommandSourceStack, ?> arg && arg.getCustomSuggestions() != null) {
                out.println(childPath + "\t" + SuggestionProviders.getName(arg.getCustomSuggestions()));
            }
            walk(child, childPath, out);
        }
    }
}
