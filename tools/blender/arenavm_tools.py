"""ArenaVM tools for Blender.

Install through Edit > Preferences > Add-ons > Install from Disk. After importing a scene
exported by `arenavm --extract`, run Object > ArenaVM: Apply Lightmaps to see a map as the game
lit it. glTF has no lightmap slot, so the exporter stores each map's baked light as an occlusion
texture on UV set 1, and this add-on multiplies it into the material.
"""
bl_info = {
    "name": "ArenaVM tools",
    "author": "ArenaVM",
    "version": (0, 1, 0),
    "blender": (4, 2, 0),
    "category": "Import-Export",
    "description": "Shows scenes exported by ArenaVM with their original baked lighting",
}

import bpy

ATLAS = "lightmap-atlas"


def _atlas_node(tree):
    for node in tree.nodes:
        if node.type == "TEX_IMAGE" and node.image and node.image.name.startswith(ATLAS):
            return node
    return None


def _principled(tree):
    for node in tree.nodes:
        if node.type == "BSDF_PRINCIPLED":
            return node
    return None


def _make_additive(material, surface):
    """A glow adds its light to what lies behind it, which a plain glTF material cannot say."""
    tree = material.node_tree
    source = surface.inputs["Emission Color"]
    colour = source.links[0].from_socket if source.links else None
    output = next((n for n in tree.nodes if n.type == "OUTPUT_MATERIAL"), None)
    if output is None:
        return
    emission = tree.nodes.new("ShaderNodeEmission")
    if colour is not None:
        tree.links.new(colour, emission.inputs["Color"])
    transparent = tree.nodes.new("ShaderNodeBsdfTransparent")
    add = tree.nodes.new("ShaderNodeAddShader")
    tree.links.new(emission.outputs[0], add.inputs[0])
    tree.links.new(transparent.outputs[0], add.inputs[1])
    tree.links.new(add.outputs[0], output.inputs["Surface"])
    if hasattr(material, "surface_render_method"):
        material.surface_render_method = "BLENDED"


def apply_lightmap(material):
    """Light this material by its map's lightmap alone. True when it had one."""
    if not material.use_nodes:
        return False
    tree = material.node_tree
    atlas, surface = _atlas_node(tree), _principled(tree)
    if surface is None:
        return False
    if material.get("arenavm_additive"):
        _make_additive(material, surface)
        return False
    base = surface.inputs["Base Color"]
    if atlas is None:
        # Props and characters have no bake. The game shows them at their texture's own
        # brightness until a map's lights reach them, so do the same here.
        if base.links:
            tree.links.new(base.links[0].from_socket, surface.inputs["Emission Color"])
            surface.inputs["Emission Strength"].default_value = 1.0
            for link in list(base.links):
                tree.links.remove(link)
            base.default_value = (0.0, 0.0, 0.0, 1.0)
        return False
    mix = tree.nodes.new("ShaderNodeMix")
    mix.data_type = "RGBA"
    mix.blend_type = "MULTIPLY"
    mix.inputs["Factor"].default_value = 1.0
    if base.links:
        tree.links.new(base.links[0].from_socket, mix.inputs["A"])
    else:
        mix.inputs["A"].default_value = base.default_value
    tree.links.new(atlas.outputs["Color"], mix.inputs["B"])
    tree.links.new(mix.outputs["Result"], surface.inputs["Emission Color"])
    surface.inputs["Emission Strength"].default_value = 1.0
    # Light now comes from the map's bake, so scene lights must not add to it.
    for link in list(base.links):
        tree.links.remove(link)
    base.default_value = (0.0, 0.0, 0.0, 1.0)
    surface.inputs["Roughness"].default_value = 1.0
    return True


def apply_all():
    return sum(apply_lightmap(material) for material in bpy.data.materials)


class ARENAVM_OT_apply_lightmaps(bpy.types.Operator):
    bl_idname = "arenavm.apply_lightmaps"
    bl_label = "ArenaVM: Apply Lightmaps"
    bl_description = "Light every imported ArenaVM material by its map's baked lightmap"
    bl_options = {"REGISTER", "UNDO"}

    def execute(self, context):
        self.report({"INFO"}, f"Lightmaps applied to {apply_all()} materials")
        return {"FINISHED"}


def _menu(self, context):
    self.layout.operator(ARENAVM_OT_apply_lightmaps.bl_idname)


def register():
    bpy.utils.register_class(ARENAVM_OT_apply_lightmaps)
    bpy.types.VIEW3D_MT_object.append(_menu)


def unregister():
    bpy.types.VIEW3D_MT_object.remove(_menu)
    bpy.utils.unregister_class(ARENAVM_OT_apply_lightmaps)
